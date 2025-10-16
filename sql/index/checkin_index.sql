SET search_path TO yelp;

CREATE INDEX idx_checkin_business_fk ON checkin(business_id);
CREATE INDEX idx_checkin_business_id ON checkin(business_id);
