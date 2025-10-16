SET search_path TO yelp;
SET WORK_MEM = '128MB';

ALTER TABLE review
    ADD CONSTRAINT fk_review_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID,
    ADD CONSTRAINT fk_review_user
        FOREIGN KEY (user_id) REFERENCES "user"(user_id) NOT VALID;

ALTER TABLE review VALIDATE CONSTRAINT fk_review_business;
ALTER TABLE review VALIDATE CONSTRAINT fk_review_user;
