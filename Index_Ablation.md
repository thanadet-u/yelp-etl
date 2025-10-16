# 1. With Indexes

still there time taken: 43.34ms
top reviews time taken: 48.14ms
average rating time taken: 6.37ms
top business in city time taken: 1.81s
high fives time taken: 869ms



# 2. Without Indexes

still there time taken: 181.81ms
top reviews time taken: 1.99s
average rating time taken: 1.46s
top business in city time taken: 1.99s
high fives time taken: 2.20s



<center>

| Functions             | With indexes | Without indexes | 
| --------------------- | ------------ | --------------- |
| `still_there`         | 0.043s       | 0.181s          |
| `top_reviews`         | 0.048s       | 1.99s          |
| `average_rating`      | 0.006s       | 1.46s          |
| `topBusiness_in_city` | 1.81s       | 1.99s          |
| `high_fives`          | 0.869s       | 2.20s          |

</center>
