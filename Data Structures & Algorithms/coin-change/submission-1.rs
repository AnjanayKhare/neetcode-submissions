impl Solution {
    pub fn coin_change(mut coins: Vec<i32>, amount: i32) -> i32 {

        let mut dp = vec![-1;amount as usize + 1];
        dp[0] = 0;

        for a in 1..=amount as usize{
            for &c in &coins{
                let c = c as usize;
                if c <= a{
                    if (dp[a] == -1){
                        if dp[a-c] > -1{
                            dp[a] = dp[a-c] + 1;
                        }
                    }else{
                        if dp[a-c] > -1{
                            dp[a] = min(dp[a-c] + 1, dp[a]);
                        }
                    }
                }
            }
        }
        // println!("{:?}", dp);
        dp[ amount as usize]
    }
}
