# Importing

## Rust
    - utils.rs: include connection to database, formating date, converting option to string. and functions to call the sql functions.
    - lib.rs: pub mod utils;
### Converting JSON TO CSV
    - conv_csv_business.rs: convert json business into csv, checking for invalid data
    - conv_csv_checkin.rs: convert json checkin into csv, formatting the date to  work
    - conv_csv_review.rs: convert json review into csv
    - conv_csv_tip.rs: convert json tip into csv
    - conv_csv_user.rs: convert json user into csv, spliting elite_year, and normalising it (some cases of 20,20 -> 2020)
### Loading CSV
    COPY csv into the data base
    - load_csv_business.rs
    - load_csv_checkin.rs
    - load_csv_review.rs
    - load_csv_tip.rs
    - load_csv_user.rs
### The Rest
    - make_index.rs: exectute sql code to make index
    - clean_up.rs: removing bad data. ie review with user_id that does not exists in user table. and removing review, tip, checkin where business doesn't exists.
    - execute_sql.rs: connects to database and run the sql that is given
    - all_constraint_validate.rs: runs "./sql/cv/checkin_cv.sql", "./sql/cv/review_cv.sql","./sql/cv/tip_cv.sql" using execute_sql in parallel. 
    - make_functions.rs: execute slq to create the query function in part2
    - test_function.rs: calling the function when testing
    - parallel.rs: start importing. buy calling all conv_csv_* in parallel if any finished first it then start to load. after everything is loaded. then it calls make_index. after that we clean_up and then all_constraint_validate. with timing


## SQL
    - create_schema.sql: drop yelp schema and tables if exists. then create them without fk.
    - clean_up.sql: 
    - part2_queries.sql: creating query function for part2
    ### CV. Create Constraints and validate
    - checkin_cv.sql: add business foreign key constrainsts and validate them
    - review_cv.sql: add business and user foreign key constraints. and validate them
    -tips_cs.sql: add business and user foreign key constraints. and validate them

    ### Index
    just creating indexes. seperated to run in parallel but threads overhead made it slower so no longer running in parallel but I just didnt change it back into 1 file
    - business_index.sql
    - review_index.sql
    - tip_index.slq


## script

./run.sh: cargo build --release then calles parallel.rs then make_functions.rs and lastly test_functions.rs


Instructions:
- ```docker compose up -d```
- be in "de2025t1-a1-thanadet-u"
- ```./run.sh``` (optionally run time ./run.sh)



