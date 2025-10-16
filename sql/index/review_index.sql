SET search_path TO yelp;


-- 1) Review lookups by business_id (used everywhere: joins, filters, group-bys)
CREATE INDEX IF NOT EXISTS idx_review_business_id
    ON review (business_id);
-- 5sec
-- 2) Review lookups by user_id (average_rating, joins)
CREATE INDEX IF NOT EXISTS idx_review_user_id
    ON review (user_id);
-- 5 sec

CREATE INDEX IF NOT EXISTS idx_review_year_user_biz
    ON review ((DATE_PART('year', date)), user_id, business_id);
-- 9sec


