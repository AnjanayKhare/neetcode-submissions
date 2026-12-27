impl Solution {
    pub fn longest_common_subsequence(text1: String, text2: String) -> i32 {

        let t : Vec<char> = text1.chars().collect();
        let s : Vec<char> = text2.chars().collect();
        let n = t.len();
        let m = s.len();

        let mut dp = vec![
            vec![0;m]; n
        ];


        for i in 0..n{
            for j in 0..m{
                if i != 0 && j!= 0{
                    dp[i][j] = dp[i-1][j-1];
                }

                if i>0{
                    dp[i][j] = max(dp[i][j], dp[i-1][j]);
                }
                if j>0{
                    dp[i][j] = max(dp[i][j], dp[i][j-1]);
                } 
                if s[j] == t[i]{
                    if i > 0 && j > 0{
                        dp[i][j] = max(dp[i-1][j-1] + 1, dp[i][j]);
                        // println!("here");
                    }else{
                        dp[i][j] = 1;
                        // println!("There");
                    }
                }
            }
        }

        // for i in &dp{
        //     println!("{:?}", i);
        // }

        dp[n-1][m-1]
    }
}
