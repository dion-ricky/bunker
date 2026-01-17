CREATE TABLE IF NOT EXISTS hello (
    id SERIAL PRIMARY KEY,
    message TEXT NOT NULL
);

DELETE FROM hello;
INSERT INTO hello (id, message) VALUES (1, 'Guten morgen!');