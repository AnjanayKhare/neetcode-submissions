impl Solution {
    pub fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {
        let mut dp = vec![0;cost.len() + 1];
        dp[1] = cost[0];

        for i in 2..=cost.len(){
            dp[i] = cost[i-1] + min(dp[i-1], dp[i-2]);
        }

        min(dp[cost.len()], dp[cost.len() -1])
    }
}
