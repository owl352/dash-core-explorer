CREATE TABLE addresses (
    id SERIAL PRIMARY KEY,
    address varchar(35) not null,
    balance int not null,
    tx_count int not null,
    sent int not null,
    received int not null,
    creation_height int not null references blocks(height)
);

CREATE UNIQUE INDEX addresses_address ON addresses(address);