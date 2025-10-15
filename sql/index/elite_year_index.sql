SET search_path TO yelp;

CREATE INDEX IF NOT EXISTS idx_review_year_user_biz
    ON review ( (DATE_PART('year', date)), user_id, business_id );
-- 9sec
