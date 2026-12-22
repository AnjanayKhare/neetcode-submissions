impl Solution {
    pub fn count_substrings(s: String) -> i32 {

        let s : Vec<char> = s.chars().collect();
        let n = s.len();

        let mut dp = vec![
            vec![
                false;
                n
            ];
            n
        ];


        for i in 0..n{
            dp[i][i] = true;
            if i+1 < n{
                dp[i][i+1] = s[i] == s[i+1];
            }
        }

        for l in 2..n{
            let mut i = 0;
            let mut j = l;
            while j< n{
                dp[i][j] = dp[i+1][j-1] && s[i] == s[j];
                j+=1;
                i+=1;
            }
        }

        let mut ans = 0;
        for i in 0..n{
            for j in 0..n{
                if dp[i][j]{
                    ans += 1;
                }
            }
        }

        ans
    }
}
