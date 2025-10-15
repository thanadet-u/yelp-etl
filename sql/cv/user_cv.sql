SET search_path to yelp;

ALTER TABLE "user"
    ADD CONSTRAINT pk_user
        PRIMARY KEY (user_id);
