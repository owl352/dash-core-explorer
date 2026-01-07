CREATE TABLE blocks (
    id SERIAL PRIMARY KEY,
    height int NOT NULL check(height > 0),
    hash char(64) not null,
    "timestamp" timestamp not null ,
    block_size int not null,
    txs_count int not null,
    fee int not null,
    spent_amount int not null,
    CONSTRAINT block_hash_unique UNIQUE(hash),
    CONSTRAINT block_height_unique UNIQUE (height)
);

CREATE UNIQUE INDEX block_height ON blocks (height);
CREATE UNIQUE INDEX block_timestamp ON blocks (timestamp);
CREATE UNIQUE INDEX block_hash ON blocks (hash);