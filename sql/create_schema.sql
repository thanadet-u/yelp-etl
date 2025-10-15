SET search_path TO yelp;
DROP TABLE IF EXISTS checkin;
DROP TABLE IF EXISTS tip;
DROP TABLE IF EXISTS review;
DROP TABLE IF EXISTS "user";
DROP TABLE IF EXISTS business;
DROP TABLE IF EXISTS elite_year;
DROP SCHEMA IF EXISTS yelp cascade;

CREATE SCHEMA IF NOT EXISTS yelp;
SET search_path = yelp;

CREATE TABLE IF NOT EXISTS business
(
    business_id  TEXT PRIMARY KEY,
    name         TEXT,
    address      TEXT,
    city         TEXT,
    state        VARCHAR(2),
    postal_code  TEXT,
    latitude     DOUBLE PRECISION,
    longitude    DOUBLE PRECISION,
    stars        REAL,
    review_count INTEGER,
    is_open      BOOLEAN,
    attributes   JSONB,
    categories   TEXT,
    hours        JSONB
) WITH (oids = false);

CREATE TABLE IF NOT EXISTS "user"
(
    user_id            TEXT PRIMARY KEY,
    name               TEXT,
    review_count       INTEGER,
    yelping_since      DATE,
    friends            TEXT,
    useful             INTEGER,
    funny              INTEGER,
    cool               INTEGER,
    fans               INTEGER,
    average_stars      REAL,
    compliment_hot     INTEGER,
    compliment_more    INTEGER,
    compliment_profile INTEGER,
    compliment_cute    INTEGER,
    compliment_list    INTEGER,
    compliment_note    INTEGER,
    compliment_plain   INTEGER,
    compliment_cool    INTEGER,
    compliment_funny   INTEGER,
    compliment_writer  INTEGER,
    compliment_photos  INTEGER
) WITH (oids = false);

CREATE TABLE IF NOT EXISTS elite_year
(
    user_id TEXT,
    year    INTEGER,
    PRIMARY KEY (user_id, year)
) WITH (oids = false);

CREATE TABLE IF NOT EXISTS review
(
    review_id   TEXT PRIMARY KEY,
    user_id     TEXT, -- add FK later/validate later
    business_id TEXT, -- add FK later/validate later
    stars       INTEGER,
    date        DATE,
    text        TEXT,
    useful      INTEGER,
    funny       INTEGER,
    cool        INTEGER
) WITH (oids = false);

CREATE TABLE IF NOT EXISTS checkin
(
    checkin_id  SERIAL PRIMARY KEY,
    business_id TEXT, -- add FK later/validate later
    date        DATE[]
) WITH (oids = false);

CREATE TABLE IF NOT EXISTS tip
(
    id               SERIAL PRIMARY KEY,
    text             TEXT,
    date             DATE,
    compliment_count INTEGER,
    business_id      TEXT, -- add FK later/validate later
    user_id          TEXT  -- add FK later/validate later
) WITH (oids = false);
