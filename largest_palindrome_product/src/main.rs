// Project Euler Problem 4: Largest palindrome made from the product of two 3-digit numbers

fn is_palindrome(n: u32) -> bool {
    let mut remaining: u32 = n;
    let mut reversed: u32 = 0;

    while remaining > 0 {
        reversed = reversed * 10 + (remaining % 10);
        remaining /= 10;
    }

    n == reversed
}

fn largest_palindrome_product(min_factor: u32, max_factor: u32) -> (u32, u32, u32) {
    let mut largest: u32 = 0;
    let mut best_a: u32 = 0;
    let mut best_b: u32 = 0;

    // Walk downward from max_factor so we find large products early and can prune.
    for a in (min_factor..=max_factor).rev() {
        // Since b <= a, the biggest product remaining from this point onward is a * a.
        if a * a <= largest {
            break;
        }

        for b in (min_factor..=a).rev() {
            let product: u32 = a * b;

            // Because b is decreasing, no smaller b can beat `largest` for this `a`.
            if product <= largest {
                break;
            }

            if is_palindrome(product) {
                largest = product;
                best_a = a;
                best_b = b;
                println!("{} ({} x {})", largest, best_a, best_b);
                break;
            }
        }
    }

    (largest, best_a, best_b)
}

fn main() {
    let (result, a, b) = largest_palindrome_product(100, 999);

    println!("Factors: {} x {}", a, b);
    println!("Here is the final result {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindrome_check() {
        assert!(is_palindrome(9009));
        assert!(is_palindrome(906_609));
        assert!(!is_palindrome(906_608));
    }

    #[test]
    fn example_two_digit_numbers() {
        let (palindrome, _, _) = largest_palindrome_product(10, 99);
        assert_eq!(palindrome, 9009);
    }

    #[test]
    fn euler_problem_4_three_digit_numbers() {
        let (palindrome, a, b) = largest_palindrome_product(100, 999);
        assert_eq!(palindrome, 906_609);
        assert_eq!(a * b, 906_609);
    }
}
