CREATE TABLE transactions (
    id SERIAL PRIMARY KEY,
    hash int not null,
    block_height int not null references blocks(height),
    amount int not null,
    senders VARCHAR(35)[] not null,
    receivers VARCHAR(35)[] not null,
    CONSTRAINT tx_hash_unique UNIQUE (hash)
);

CREATE UNIQUE INDEX transaction_hash on transactions(hash);