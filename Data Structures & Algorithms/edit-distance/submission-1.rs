impl Solution {
    pub fn min_distance(word1: String, word2: String) -> i32 {

        fn solve(i: usize, j:usize, s:&Vec<char>, t:&Vec<char>, dp: &mut HashMap<(usize, usize), i32>) -> i32{
            if let Some(&ans) = dp.get(&(i, j)){
                return ans;
            }

            if i == s.len(){
                return (t.len() - j) as i32;
            }

            if j == t.len(){
                return (s.len() - i) as i32;
            }

            let mut ans = i32::MAX;

            if s[i] == t[j]{
                ans = min(ans, solve(i+1, j+1, s, t, dp));
            }

            ans = min(ans, solve(i+1, j, s, t, dp) + 1); // delete a char
            ans = min(ans, solve(i+1, j+1, s, t, dp) + 1); // replace a char
            ans = min(ans, solve(i, j+1, s, t, dp) + 1); // insert a char

            dp.insert((i, j), ans);
            ans
        }

        let s: Vec<char> = word1.chars().collect();
        let t: Vec<char> = word2.chars().collect();

        let mut dp = HashMap::new();

        solve(0, 0, &s, &t, &mut dp)

    }
}
