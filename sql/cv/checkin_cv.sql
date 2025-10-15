SET search_path TO yelp;

ALTER TABLE checkin
    ADD CONSTRAINT fk_checkin_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID;

ALTER TABLE checkin VALIDATE CONSTRAINT fk_checkin_business;