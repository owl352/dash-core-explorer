CREATE TABLE addresses (
    id SERIAL PRIMARY KEY,
    address varchar(35) not null,
    creation_height int not null references blocks(height),
    CONSTRAINT address_unique UNIQUE(address)
);

CREATE UNIQUE INDEX addresses_address ON addresses(address);