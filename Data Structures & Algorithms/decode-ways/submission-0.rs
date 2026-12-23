impl Solution {
    pub fn num_decodings(s: String) -> i32 {
        
        let s : Vec<char> = s.chars().collect();
        let n = s.len();

        if s[0] == '0'{
            return 0;
        }

        // DP
        let mut dp = vec![0;n];
        dp[0] = 1; // 1st char only one choice
        for i in 1..n{
            let mut curr = 0;
            let mut prev = 0;

            if s[i] != '0'{
                dp[i] += dp[i-1]
            }

            if s[i-1] == '1' || (s[i-1] == '2' && s[i] <= '6'){
                if i > 1{
                    dp[i] += dp[i-2];
                }else{
                    dp[i] += 1;
                }
            }
            
        }

        println!("{:?}", dp);
        dp[n-1]
    }
}
