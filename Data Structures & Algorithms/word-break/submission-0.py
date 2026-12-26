class Solution:
    def wordBreak(self, s: str, wordDict: List[str]) -> bool:

        from functools import cache
        words = set(wordDict)
        @cache
        def solve(i, j):
            if s[i:j+1] in words:
                return True
            

            for k in range(i, j):
                if solve(i, k) and solve(k+1, j):
                    return True

            return False
        

        return solve(0, len(s))
