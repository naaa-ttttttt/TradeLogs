-- Add migration script here
ALTER TABLE users
ALTER COLUMN email TYPE VARCHAR(250);
