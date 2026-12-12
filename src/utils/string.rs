use super::{geometry::Position2d, grid::Grid};

pub fn lines_to_grid(lines: Vec<String>) -> Grid<char> {
    let mut grid = Grid::<char>::new();

    for (x, s) in lines.iter().enumerate() {
        for (y, c) in s.chars().enumerate() {
            grid.insert(Position2d::new(x as i32, y as i32), c);
        }
    }
    grid
}

pub fn repeatedly(s: &str, length: usize) -> String {
    let mut ret = String::with_capacity(length);
    let mut n = length;

    while n > 0 {
        let p = if s.len() > n { &s[0..n] } else { &s };
        ret.push_str(p);
        n -= p.len();
    }

    ret
}

pub fn permutations(alphabet: &[char], length: usize) -> Vec<String> {
    if alphabet.is_empty() || length == 0 {
        return vec![];
    } else if alphabet.len() == 1 || length == 1 {
        let mut res = vec![];
        for c in alphabet {
            res.push(c.to_string());
        }

        return res;
    } else {
        let permutations = permutations(&alphabet, length - 1);
        let mut res: Vec<String> = vec![];

        for p in &permutations {
            for c in alphabet {
                let mut n = p.clone();
                n.push(c.clone());
                res.push(n);
            }
        }

        return res;
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::string::*;

    #[test]
    fn repeatedly_test() {
        assert_eq!(repeatedly("abc".to_string(), 10), "abcabcabca");
        assert_eq!(repeatedly("abcabc".to_string(), 10), "abcabcabca");
        assert_eq!(repeatedly("abcabc".to_string(), 2), "ab");
    }
}
