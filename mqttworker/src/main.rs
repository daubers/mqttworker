pub mod configuration;
pub mod containers;
mod commands;

use clap::Parser;
use regex::Regex;
use std::sync::Arc;
use std::time::Duration;


use crate::configuration::{Config, JobDefinition, Task};
use crate::containers::run_task;
use mqtt_common::publish::MqttMessage;
use mqttworker_api::{WorkerAnnouncement, WorkerAnnouncementType};
mod capabilities;
use mqtt_common::broker::connect_client_async;
use tokio;
use tokio::signal::unix::{SignalKind, signal};
use tokio::task;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::time::{interval_at, Instant, MissedTickBehavior};
const QOS: &[i32] = &[1, 1];
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    configuration_file: String,
    #[arg(short, long)]
    job_definition_file: String
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let configuration = Arc::new(Config::new(&args.configuration_file));
    let mqtt_client = Arc::new(connect_client_async(configuration.broker.clone()).await.unwrap());
    // Announce ourselves (previously done inside connect_client_async via send_online).
    let online = WorkerAnnouncement::new("worker_tmp_id".to_string(), WorkerAnnouncementType::Online, None);
    mqtt_client.client.publish(online.message()).await.expect("Can't publish");
    let conf_file = args.configuration_file.clone();


    let worker_topic_regex = Regex::new(&*(r"/workers/".to_string() + &configuration.node_name.to_string() + &r"/(?<cmd>([a-z]?[A-Z]?[0-9]?)+)".to_string())).unwrap();
    println!("Worker topic regex: {:#?}", worker_topic_regex);

    let tasks: Task = match JobDefinition::new(&args.job_definition_file).job.first_key_value() {
        None => {panic!()}
        Some((_k, v)) => v.clone()[0].clone()
    };
    run_task(tasks, mqtt_client.clone(),Some("main".to_string())).await;
    // Publish capabilities at the start of every minute.
    let capabilities_task = tokio::spawn(async move {
        let period = Duration::from_secs(60);
        let into_minute = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() % 60;
        let first_tick = Instant::now() + Duration::from_secs(60 - into_minute);
        let mut ticker = interval_at(first_tick, period);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            let conf = Arc::new(Config::new(conf_file.as_str()));
            let mqtt_client_c = connect_client_async(conf.broker.clone()).await.expect("Can't connect sync mqtt client");
            let node_name = conf.node_name.clone().as_str().to_string();
            let capabilities_announcement = capabilities::collect_capabilities(node_name);
            mqtt_client_c.client.publish(capabilities_announcement.message()).await.expect("Can't publish message");
            mqtt_client_c.client.disconnect(None).await.expect("Can't disconnect");
        }
    });

    println!("Subscribing to topics: {:?}", configuration.broker.topics);
    let sub_opts = vec![paho_mqtt::SubscribeOptions::with_retain_as_published(); configuration.broker.topics.len()];
    mqtt_client.client.subscribe_many_with_options(&*configuration.broker.topics, QOS, &sub_opts, None)
        .await.expect("TODO: panic message");

    let _shutdown_task = task::spawn_blocking(async move || {
        let mut sig_int_handler = signal(SignalKind::interrupt()).expect("Can't create signal");
        let mut sig_term_handler = signal(SignalKind::terminate()).expect("Can't create signal");
        let mut sig_hup_handler = signal(SignalKind::hangup()).expect("Can't create signal");

        // Wait while the jobs run
        tokio::select! {
            _ = sig_int_handler.recv() => println!("SIGINT"),
            _ = sig_term_handler.recv() => println!("SIGTERM"),
            _ = sig_hup_handler.recv() => println!("SIGHUP"),
        }
        println!("terminating the process...");
        capabilities_task.abort();
        //mqtt_client.client.disconnect(None).await.expect("Can't disconnect client");
    }).await.expect("TODO: panic message");

    while let Ok(msg_opt) = mqtt_client.message_stream.recv().await {
        if let Some(msg) = msg_opt {
            if msg.retained() {
                print!("(R) ");
            }
            println!("{}", msg);
            let worker_command = worker_topic_regex.captures(msg.topic());
            println!("Worker command: {:#?}", worker_command);
            match worker_command{
                None => {println!("No worker command")}
                Some(cmd) => {
                    commands::start_job(&msg, cmd, mqtt_client.clone()).await;
                }
            }

            match msg.topic() {
                &_ => {println!("Unknown topic {:#?}", msg.topic())}
            }
        }
        else {
            // A "None" means we were disconnected. Try to reconnect...
            println!("Lost connection. Attempting reconnect.");
            while let Err(err) = mqtt_client.client.reconnect().await {
                println!("Error reconnecting: {}", err);
                smol::Timer::after(Duration::new(10, 0)).await;
            }
        }
    }


}