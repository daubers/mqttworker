// @generated automatically by Diesel CLI.

diesel::table! {
    gpus (id) {
        id -> Int4,
        name -> Text,
        memory -> Nullable<Int8>,
    }
}

diesel::table! {
    worker_to_gpus (id) {
        id -> Int4,
        worker_id -> Nullable<Int4>,
    }
}

diesel::table! {
    workers (id) {
        id -> Int4,
        #[max_length = 255]
        name -> Varchar,
        last_seen -> Nullable<Timestamp>,
        cpus -> Nullable<Int4>,
        ram -> Nullable<Int8>,
        disk -> Nullable<Float8>,
        gpu -> Nullable<Int4>,
        tags -> Nullable<Jsonb>,
        available -> Bool,
    }
}

diesel::joinable!(worker_to_gpus -> workers (worker_id));

diesel::allow_tables_to_appear_in_same_query!(gpus, worker_to_gpus, workers,);
