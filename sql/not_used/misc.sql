SET search_path TO yelp;

CREATE INDEX IF NOT EXISTS idx_review_business_id ON review(business_id);
CREATE INDEX IF NOT EXISTS idx_review_business_useful ON review(business_id, useful DESC);