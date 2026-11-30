CREATE TABLE gpus (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    memory BIGINT
);

CREATE TABLE worker_to_gpus
(
    id        SERIAL PRIMARY KEY,
    worker_id INTEGER,
    CONSTRAINT fk_worker_id
        FOREIGN KEY (worker_id)
        REFERENCES workers (id)
);


