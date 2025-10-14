SET search_path TO yelp;

-- delete reviews with non-existent user
DELETE FROM review r
WHERE r.review_id IN (
    select r.review_id FROM review r LEFT JOIN "user" u USING (user_id) WHERE u.user_id is NULL
);

-- select r.review_id FROM review r LEFT JOIN "user" u USING (user_id) WHERE u.user_id is NULL;

-- DELETE FROM tip
-- WHERE ctid IN (
--     SELECT t.ctid
--     FROM tip t
--              JOIN (
--         SELECT user_id, business_id, date, text, compliment_count
--         FROM tip
--         GROUP BY user_id, business_id, date, text, compliment_count
--         HAVING COUNT(*) > 1
--     ) dup ON t.user_id = dup.user_id
--         AND t.business_id = dup.business_id
--         AND t.date = dup.date
--         AND t.text = dup.text
--         AND t.compliment_count = dup.compliment_count
--     WHERE t.ctid NOT IN (
--         SELECT MIN(t2.ctid)
--         FROM tip t2
--         GROUP BY t2.user_id, t2.business_id, t2.date, t2.text, t2.compliment_count
--         HAVING COUNT(*) > 1
--     )
-- );





