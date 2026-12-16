use crate::db::establish_connection;
use crate::models::workers::{CreateWorkers, UpdateWorkers, Workers};
use mqttworker_api::{parse_message, MessageType, WorkerAnnouncementType};
use paho_mqtt::Message;

pub fn process_message(message: Message) {
    let connection = &mut establish_connection();
    match parse_message(message.topic(), &message.payload_str()) {
        Some(message_struct) => {
            match message_struct {
                MessageType::Capabilities(msg) => {
                    let db_results = Workers::search_by_message(connection, &msg).unwrap();
                    println!("db_results: {:?}", db_results);
                    if db_results.is_empty() {
                        // create new record
                        Workers::create(
                            connection,
                            &CreateWorkers {
                                id: None,
                                name: msg.message_config.worker_id,
                                last_seen: None,
                                cpus: None,
                                ram: None,
                                disk: None,
                                gpu: None,
                                tags: None,
                                available: true,
                            },
                        )
                        .unwrap();
                    } else {
                        for item in db_results {
                            println!("Worker found: {:?}", item);
                            Workers::update(
                                connection,
                                item.id,
                                &UpdateWorkers {
                                    name: Some(msg.message_config.worker_id.clone()),
                                    last_seen: Some(Option::from(mqttworker_api::worker::now_primitive())),
                                    cpus: Some(Some(msg.num_cores as i32)),
                                    ram: Some(Some(msg.available_memory as i64)),
                                    disk: None,
                                    gpu: None,
                                    tags: None,
                                    available: true,
                                },
                            )
                            .unwrap();
                        }
                    }
                }
                MessageType::Announcement(msg) => {
                    let available = match msg.announcement_type {
                        WorkerAnnouncementType::Online => true,
                        WorkerAnnouncementType::ShutdownUnexpected => false,
                        WorkerAnnouncementType::ShutdownExpected => false,
                    };
                    let db_results = Workers::search_by_message(connection, &msg).unwrap();
                    if db_results.is_empty() {
                        // create new record
                        Workers::create(
                            connection,
                            &CreateWorkers {
                                id: None,
                                name: msg.message_config.worker_id,
                                last_seen: None,
                                cpus: None,
                                ram: None,
                                disk: None,
                                gpu: None,
                                tags: None,
                                available,
                            },
                        )
                        .unwrap();
                    } else {
                        for item in db_results {
                            println!("Worker found: {:?}", item);
                            Workers::update(
                                connection,
                                item.id,
                                &UpdateWorkers {
                                    name: Some(msg.message_config.worker_id.clone()),
                                    last_seen: Some(Option::from(mqttworker_api::worker::now_primitive())),
                                    cpus: None,
                                    ram: None,
                                    disk: None,
                                    gpu: None,
                                    tags: None,
                                    available,
                                },
                            )
                            .unwrap();
                        }
                    }
                }
                MessageType::WorkerRequest(_) => {}
                _ => {}
            }
        }
        None => todo!(),
    }
}
