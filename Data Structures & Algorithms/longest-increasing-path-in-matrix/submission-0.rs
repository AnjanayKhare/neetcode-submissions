impl Solution {
    fn solve(i: usize, j:usize, dp: &mut Vec<Vec<i32>>, matrix : &Vec<Vec<i32>>) -> i32{
        if dp[i][j] != -1{
            return dp[i][j];
        }

        let mut ans = 0;

        if i>0 && matrix[i][j] < matrix[i-1][j]{
            ans = max(Self::solve(i-1, j, dp, matrix), ans);
        }
        if i<matrix.len() - 1 && matrix[i][j] < matrix[i+1][j]{
            ans = max(Self::solve(i+1, j, dp, matrix), ans);
        }
        if j>0 && matrix[i][j] < matrix[i][j-1]{
            ans = max(Self::solve(i, j-1, dp, matrix), ans);
        }
        if j< matrix[0].len() - 1 && matrix[i][j] < matrix[i][j+1]{
            ans = max(Self::solve(i, j+1, dp, matrix),ans);
        }

        dp[i][j] = ans + 1;
        ans + 1
    }
    pub fn longest_increasing_path(matrix: Vec<Vec<i32>>) -> i32 {
        let n = matrix.len();
        let m = matrix[0].len();
        let mut dp = vec![vec![-1;m];n];

        let mut ans = 0;
        for i in 0..n{
            for j in 0..m{
                ans = max(ans, Self::solve(i, j, &mut dp, &matrix));
            }
        }

        ans
    }
}
