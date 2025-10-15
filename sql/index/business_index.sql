SET search_path TO yelp;

-- 3) Business filtered by city (topBusiness_in_city, high_fives)
CREATE INDEX IF NOT EXISTS idx_business_city
    ON business (city);

-- 4) Business filtered by state + open flag (still_there)
CREATE INDEX IF NOT EXISTS idx_business_state_isopen
    ON business (state, is_open);

-- probe businesses in a city fast (+ allow quick prefilter by review_count)
CREATE INDEX IF NOT EXISTS idx_business_city_reviewcount
    ON business (city, review_count DESC);

-- year-join to elite_year; avoid function calls at runtime
CREATE INDEX IF NOT EXISTS idx_review_user_year_biz
    ON review (user_id, (EXTRACT(YEAR FROM date)), business_id);
-- 8sec
