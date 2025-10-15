SET search_path TO yelp;

ALTER TABLE business
    ADD CONSTRAINT pk_business
        PRIMARY KEY (business_id);

