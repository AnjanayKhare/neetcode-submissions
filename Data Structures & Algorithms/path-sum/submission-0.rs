// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

use std::rc::Rc;
use std::cell::RefCell;

fn solve( root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32, mut curr : i32 ) -> bool{
    if let Some(r) = root{
        let r = r.borrow();
        curr += r.val;
        let left_ans = solve(r.left.clone(), target_sum, curr);
        let right_ans = solve(r.right.clone(), target_sum, curr);
        if r.right.is_none() && r.left.is_none(){
            return curr == target_sum;
        }
        return left_ans||right_ans;
    }
    false
}
impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> bool {
        
        solve(root, target_sum, 0)
    }
}
