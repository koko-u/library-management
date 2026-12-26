-- Add down migration script here
DROP EXTENSION "uuid-ossp";
DROP EXTENSION "pg_trgm";
DROP EXTENSION "moddatetime";
DROP EXTENSION "citext";