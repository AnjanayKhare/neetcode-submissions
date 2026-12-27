impl Solution {

    fn solve(i:usize, buying: bool, prices: &Vec<i32>, dp : &mut HashMap<(usize, bool), i32>) -> i32{
        if i>= prices.len(){
            return 0;
        }


        if let Some(&ans) = dp.get(&(i, buying)){
            return ans;
        }
        let mut ans = Self::solve(i+1, buying, prices, dp);
        if buying{
            ans = max(ans, Self::solve(i+1, !buying, prices, dp) - prices[i] )
        }else{
            ans = max(ans, Self::solve(i+2, !buying, prices, dp) + prices[i] )
        }
        dp.insert((i, buying), ans);
        ans
    }
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut dp = HashMap::new();
        Self::solve(0, true, &prices, &mut dp)
    }
}
