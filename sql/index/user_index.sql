SET search_path TO yelp;

CREATE INDEX idx_user_review_count ON "user"(review_count);
CREATE INDEX idx_user_average_stars ON "user"(average_stars);
