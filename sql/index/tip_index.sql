SET search_path TO yelp;

CREATE INDEX idx_review_user_id_covering ON review(user_id) INCLUDE (review_id);
