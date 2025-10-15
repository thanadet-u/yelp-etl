SET search_path TO yelp;

DELETE FROM review r
WHERE r.review_id IN (
                    SELECT review_id
                    FROM review r
                    WHERE NOT EXISTS (SELECT 1 FROM "user" u WHERE u.user_id = r.user_id)
);

DELETE FROM review  r WHERE NOT EXISTS (SELECT 1 FROM business b WHERE b.business_id = r.business_id);
DELETE FROM tip     t WHERE NOT EXISTS (SELECT 1 FROM business b WHERE b.business_id = t.business_id);
DELETE FROM checkin c WHERE NOT EXISTS (SELECT 1 FROM business b WHERE b.business_id = c.business_id);
