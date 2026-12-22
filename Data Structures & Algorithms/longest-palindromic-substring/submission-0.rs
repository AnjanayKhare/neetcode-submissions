impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let s : Vec<char> = s.chars().collect();
        let n = s.len();

        let mut dp = vec![vec![false;n];n];

        for i in 0..n{
            dp[i][i] = true;
            if i+1 < n && s[i] == s[i+1]{
                dp[i][i+1] = true;
            }
        }

        let mut mx = 1;
        let mut ans_i = 0;
        let mut ans_j = 0;

        for length in 2..n{
            let mut i = 0;
            let mut j = length;

            while j<s.len(){
                dp[i][j] = dp[i+1][j-1] && s[i] == s[j];
                
                j+=1;
                i+=1;
            }
        }

        for i in 0..n{
            for j in 0..n{
                if dp[i][j] && mx < j-i+1{
                    mx = j-i+1;
                    ans_i = i;
                    ans_j = j;
                }
            }
        }

        
        s[ans_i..ans_j+1].iter().collect()
    }
}
