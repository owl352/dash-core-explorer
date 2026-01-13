CREATE TABLE blocks (
    height int NOT NULL check(height > 0) PRIMARY KEY,
    hash char(64) not null,
    version int not null,
    "timestamp" timestamp not null ,
    block_size int not null,
    txs_count int not null,
    fee bigint not null,
    credit_pool_balance bigint,
    CONSTRAINT block_hash_unique UNIQUE(hash),
    CONSTRAINT block_height_unique UNIQUE (height)
);

CREATE UNIQUE INDEX block_height ON blocks (height);
CREATE INDEX block_timestamp ON blocks (timestamp);
CREATE UNIQUE INDEX block_hash ON blocks (hash);