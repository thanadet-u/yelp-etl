SET WORK_MEM = '64MB';
SHOW WORK_MEM;
SET search_path TO yelp;

-- delete reviews with non-existent user
DELETE FROM review r
WHERE r.review_id IN (
    select r.review_id FROM review r LEFT JOIN "user" u USING (user_id) WHERE u.user_id is NULL
);

ALTER TABLE review
    ADD CONSTRAINT fk_review_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID,
    ADD CONSTRAINT fk_review_user
        FOREIGN KEY (user_id) REFERENCES "user"(user_id) NOT VALID;

ALTER TABLE tip
    ADD CONSTRAINT fk_tip_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID,
    ADD CONSTRAINT fk_tip_user
        FOREIGN KEY (user_id) REFERENCES "user"(user_id) NOT VALID;

ALTER TABLE checkin
    ADD CONSTRAINT fk_checkin_business
        FOREIGN KEY (business_id) REFERENCES business(business_id) NOT VALID;

ALTER TABLE review VALIDATE CONSTRAINT fk_review_business;
ALTER TABLE review VALIDATE CONSTRAINT fk_review_user;

ALTER TABLE tip VALIDATE CONSTRAINT fk_tip_business;
ALTER TABLE tip VALIDATE CONSTRAINT fk_tip_user;

ALTER TABLE checkin VALIDATE CONSTRAINT fk_checkin_business;