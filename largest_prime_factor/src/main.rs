// Project Euler Problem 3: Largest prime factor of 600,851,475,143
// (Note: originally considered Pollard's rho algorithm for prime factorization;
// shrinking trial division up to sqrt(n) solves 600,851,475,143 in ~3,400 steps.)

fn largest_prime_factor(mut n: u64) -> u64 {
    let mut largest: u64 = 0;

    // Divide out all factors of 2 first so we only test odd candidates afterward.
    if n % 2 == 0 {
        largest = 2;
        println!("{}", 2);
        while n % 2 == 0 {
            n /= 2;
        }
    }

    // Check odd factors 3, 5, 7, ... while factor^2 <= remaining n.
    let mut factor: u64 = 3;
    while factor * factor <= n {
        if n % factor == 0 {
            largest = factor;
            println!("{}", factor);
            while n % factor == 0 {
                n /= factor;
            }
        }
        factor += 2;
    }

    // If anything greater than 1 remains, that remainder itself is prime.
    if n > 1 {
        largest = n;
        println!("{}", n);
    }

    largest
}

fn main() {
    let target: u64 = 600_851_475_143;
    let result: u64 = largest_prime_factor(target);

    println!("Here is the final result {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_from_problem() {
        assert_eq!(largest_prime_factor(13_195), 29);
    }

    #[test]
    fn euler_problem_3() {
        assert_eq!(largest_prime_factor(600_851_475_143), 6857);
    }
}
