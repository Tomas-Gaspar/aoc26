use std::collections::HashSet;

pub fn solve(input: &str) {
    println!("Day 4");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn cost(barcode: &str) -> u32 {
    let chars: HashSet<char> = barcode.chars().filter(|c| *c != '?').collect();
    let barcode: Vec<char> = barcode.chars().collect();

    if chars.len() <= 1 {
        return 1;
    }

    for i in chars.len()..barcode.len() {
        let mut portion: Vec<&char> = barcode.iter().take(i).collect();
        let mut fail = false;

        for j in 1..=barcode.len().div_ceil(i) {
            for k in 0..i { 
                let pos = j * i + k;
                
                if *portion[k] != barcode[pos] {
                    if *portion[k] != '?' && barcode[pos] != '?' {
                        fail = true;
                        break;
                    } else if barcode[pos] != '?' {
                        portion[k] = &barcode[pos];
                    }
                }

                if pos == barcode.len() - 1 {
                    return portion.len() as u32;
                }
            }
            if fail {
                break;
            }
        }
    }

    barcode.len() as u32
}

fn part1(input: &str) -> u32 {
    let barcodes: Vec<&str> = input.split_ascii_whitespace().collect();
    let mut total = 0;

    for code in barcodes {
        total += cost(code);
    }

    total
}

fn part2(input: &str) -> u32 {
    let barcode = input.split_ascii_whitespace().collect::<String>();

    cost(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cost() {
        assert_eq!(cost("rgbrgbrgbr"), 3);
        assert_eq!(cost("?rv"), 2);
        assert_eq!(cost("o??v???y"), 5);
        assert_eq!(cost("??bg?v??"), 4);
        assert_eq!(cost("??b?????"), 1);
        assert_eq!(cost("???"), 1);

        assert_eq!(cost("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16)
    }
}
