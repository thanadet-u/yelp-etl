SET search_path TO yelp;

-------------------------------------------------------------
CREATE OR REPLACE FUNCTION top_reviews(b_id TEXT)
    RETURNS TABLE
            (
                user_id TEXT,
                name    TEXT,
                stars   INTEGER,
                text    TEXT
            )
AS
$$
SELECT r.user_id,
       u.name,
       r.stars,
       r.text
FROM review r
         JOIN "user" u USING (user_id)
WHERE r.business_id = b_id
ORDER BY r.stars DESC, r.useful DESC
LIMIT 7;
$$ LANGUAGE sql;

-- SELECT * FROM top_reviews('Pns2l4eNsfO8kk83dixA6A');
-------------------------------------------------------------




CREATE OR REPLACE FUNCTION still_there(state_code VARCHAR)
    RETURNS TABLE
            (
                business_id  TEXT,
                name         TEXT,
                full_address TEXT,
                latitude     DOUBLE PRECISION,
                longitude    DOUBLE PRECISION,
                stars        REAL
            )
AS
$$
SELECT business_id,
       name,
       address || ', ' || city || ', ' || state || ' ' || postal_code AS full_address,
       latitude,
       longitude,
       stars
FROM business
WHERE state = state_code
  AND is_open = TRUE
ORDER BY review_count DESC
LIMIT 9;
$$ LANGUAGE sql;

-- SELECT * FROM still_there('CA');

-------------------------------------------------------------




CREATE OR REPLACE FUNCTION average_rating(u_id TEXT)
    RETURNS TABLE
            (
                name       TEXT,
                avg_rating REAL
            )
AS
$$
SELECT u.name,
       AVG(r.stars)::REAL AS avg_rating
FROM "user" u
         JOIN review r ON r.user_id = u.user_id
WHERE u.user_id = u_id
GROUP BY u.name;
$$ LANGUAGE sql;


-- SELECT * FROM average_rating('qVc8ODYU5SZjKXVBgXdI7w');
-------------------------------------------------------------




CREATE OR REPLACE FUNCTION topBusiness_in_city(
    p_city TEXT,
    p_elite_cnt INTEGER,
    p_top_cnt INTEGER
)
    RETURNS TABLE
            (
                business_id        TEXT,
                name               TEXT,
                full_address       TEXT,
                review_count       INTEGER,
                stars              REAL,
                elite_review_count INTEGER
            )
    LANGUAGE sql
AS
$$
WITH businesses_in_city AS NOT MATERIALIZED (SELECT b.business_id,
                                                    b.name,
                                                    (b.address || ', ' || b.city || ', ' || b.state || ' ' || b.postal_code) AS full_address,
                                                    b.review_count,
                                                    b.stars
                                             FROM business b
                                             WHERE b.city = p_city),
     elite_counts AS NOT MATERIALIZED (
         -- Count DISTINCT elite users who reviewed the business in the year they were elite.
         SELECT r.business_id,
                COUNT(DISTINCT e.user_id) AS elite_review_count
         FROM review r
                  JOIN businesses_in_city bic ON r.business_id = bic.business_id
                  JOIN elite_year e
                       ON e.user_id = r.user_id
                           AND DATE_PART('year', r.date) = e.year
         GROUP BY r.business_id)
SELECT bic.business_id,
       bic.name,
       bic.full_address,
       bic.review_count,
       bic.stars,
       ec.elite_review_count
FROM businesses_in_city bic
         JOIN elite_counts ec ON ec.business_id = bic.business_id
WHERE ec.elite_review_count > p_elite_cnt
ORDER BY ec.elite_review_count DESC, bic.stars DESC, bic.review_count DESC
LIMIT p_top_cnt;
$$;


-----
-- SELECT * FROM topBusiness_in_city('Philadelphia', 5,5);
-------------------------------------------------------------




CREATE OR REPLACE FUNCTION high_fives(
    p_city TEXT,
    p_top_count INTEGER
)
    RETURNS TABLE
            (
                business_id              TEXT,
                name                     TEXT,
                full_address             TEXT,
                review_count             INTEGER,
                stars                    REAL,
                five_star_percentage     NUMERIC,
                two_plus_star_percentage NUMERIC
            )
AS
$$
WITH review_stats AS (SELECT r.business_id,
                             COUNT(*)                                 AS total_reviews,
                             COUNT(CASE WHEN r.stars = 5 THEN 1 END)  AS five_star_count,
                             COUNT(CASE WHEN r.stars >= 2 THEN 1 END) AS two_plus_star_count
                      FROM review r
                               JOIN
                           business b ON r.business_id = b.business_id
                      WHERE b.city = $1
                      GROUP BY r.business_id
                      HAVING COUNT(*) >= 15)
SELECT b.business_id,
       b.name,
       b.address || ', ' || b.city || ', ' || b.state || ' ' || b.postal_code AS full_address,
       b.review_count,
       b.stars,
       ROUND((rs.five_star_count * 100.0 / rs.total_reviews)::NUMERIC, 2)     AS five_star_percentage,
       ROUND((rs.two_plus_star_count * 100.0 / rs.total_reviews)::NUMERIC, 2) AS two_plus_star_percentage
FROM business b
         JOIN
     review_stats rs ON b.business_id = rs.business_id
WHERE b.city = $1
ORDER BY (rs.five_star_count * 100.0 / rs.total_reviews) DESC
LIMIT $2;
$$ LANGUAGE sql;

