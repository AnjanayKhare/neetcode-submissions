impl Solution {
    pub fn change(amount: i32, coins: Vec<i32>) -> i32 {

        let amount = amount as usize;
        let n = coins.len();
        let mut dp = vec![ vec![ 1; amount+ 1 ] ; n ];

        for i in 0..n{
            let coin_value = coins[i] as usize;
            for j in 1..=amount{
                if j >= coin_value{
                    dp[i][j] = dp[i][j-coin_value];
                }else{
                    dp[i][j] = 0;
                }

                if i > 0{
                    dp[i][j] += dp[i-1][j];
                }
            }
        }

        dp[n-1][amount]
    }
}
