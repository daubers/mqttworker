mod configuration;

use std::{env, fs};
use std::fmt::Debug;
use std::process::exit;
use clap::{Args, Parser, Subcommand};
use mqtt_common::publish::MqttMessage;
use mqttworker_api::{WorkerStartJobMessage, ANNOUNCEMENTS_TOPIC, CAPABILITIES_TOPIC, parse_message};
use mqtt_common::broker::{Broker, Credentials};
use mqttworker_api::worker::{FromMessage, Worker};
use crate::configuration::CliConfig;

#[derive(Debug, Parser)] // requires `derive` feature
#[command(name = "Worker CLI")]
#[command(about = "CLI for dealing with worker jobs", long_about = None)]
struct Cli {
    #[clap(flatten)]
    global_opts: GlobalOpts,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Args)]
struct GlobalOpts {
    #[arg(long, short, env = "MQTTWORKER_CLIENT_CONFIG_PATH", default_value = "~/.mqttworker/cli_config.yaml")]
    configuration_file_path: String,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Job {
        #[command(subcommand)]
        job_commands: JobCommands,
    },
    Workers {
        #[command(subcommand)]
        worker_commands: WorkerCommands
    }
}

#[derive(Debug, Subcommand)]
enum JobCommands {
    #[command(name = "run")]
    Run {
        //Path to the Job yaml file
        #[arg(long, short)]
        job_file_path: String,
        // Follow the output from the job
        #[arg(long, short)]
        follow: bool,
    },
}

#[derive(Debug, Subcommand)]
enum WorkerCommands {
    #[command(name = "list")]
    List,
}


fn start_job( _job_file_path: String){
    println!("Starting job");
}

fn load_broker_config(path_to_config: Option<String>) -> Broker {
     match path_to_config {
        None => {
            let credentials = match env::var("MQTT_USERNAME") {
                Ok(_) => {Some(Credentials {
                    username: env::var("MQTT_USERNAME").unwrap_or("Missing MQTT_USERNAME env variable".to_string()),
                    password: env::var("MQTT_PASSWORD").unwrap_or("Missing MQTT_PASSWORD env variable".to_string()),
                })}
                Err(_) => {None}
            };
            Broker {
                broker_uri: env::var("MQTT_BROKER_URI").unwrap_or("Missing MQTT_BROKER_URI env variable".to_string()),
                broker_authenticate: env::var("MQTT_AUTHENTICATION").is_ok(),
                credentials,
                topics: vec![],
                }
            }
        Some(path) => {
            let file_contents = fs::read_to_string(path).expect("Can't read config file");
            let config: Broker = toml::from_str(file_contents.as_str()).expect("Can't parse config file");
            config
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let config = CliConfig::from_file(&cli.global_opts.configuration_file_path);
    let mqttc = mqtt_common::broker::connect_client_sync(&config.broker).expect("Can't connect sync mqtt client");
    match cli.command {
        Commands::Job { job_commands } => {
            match job_commands {
                JobCommands::Run { job_file_path, .. } => {
                    let job: String = match fs::read_to_string(job_file_path){
                        Ok(job) => job,
                        Err(err) => {
                            println!("Can't read job file: {}", err);
                            std::process::exit(1);
                        }
                    };
                    let message = WorkerStartJobMessage::new(config.client_name,"sample1".to_string() , uuid::Uuid::new_v4(), job);
                    match mqttc.publish(message.message().clone()) {
                        Ok(_) => (),
                        Err(_e) => {}
                    };
                }
            }
        },
        Commands::Workers { worker_commands } => {
            match worker_commands {
                WorkerCommands::List => {
                    match mqttc.subscribe_many_same_qos(&*vec![ANNOUNCEMENTS_TOPIC, CAPABILITIES_TOPIC], 1){
                        Ok(_) => {}
                        Err(_) => {
                            print!("Can't subscribe to announcement topics");
                            exit(1);
                        }
                    };
                    let rx_queue = mqttc.start_consuming();
                    let _workers: Vec<Worker> = Vec::new();
                    for mqttmsg in rx_queue.iter() {
                        if let Some(mqttmsg) = mqttmsg {
                            println!("{:#}", mqttmsg);
                            let this_worker = Worker::from_message(parse_message(mqttmsg.topic(), &mqttmsg.payload_str()).unwrap());
                            match this_worker {
                                Some(worker) => {println!("{:?}", worker)}
                                None => {}
                            }
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }
}
