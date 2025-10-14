SET search_path TO yelp;

ALTER TABLE tip
    ADD CONSTRAINT fk_tip_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID,
    ADD CONSTRAINT fk_tip_user
        FOREIGN KEY (user_id) REFERENCES "user"(user_id) NOT VALID;

ALTER TABLE tip VALIDATE CONSTRAINT fk_tip_business;
ALTER TABLE tip VALIDATE CONSTRAINT fk_tip_user;