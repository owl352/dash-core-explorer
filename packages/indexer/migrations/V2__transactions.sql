CREATE TABLE transactions (
    id SERIAL PRIMARY KEY,
    hash char(64) not null,
    type int not null,
    block_height int not null references blocks(height),
    amount bigint not null
);

CREATE UNIQUE INDEX transaction_hash ON transactions(hash);