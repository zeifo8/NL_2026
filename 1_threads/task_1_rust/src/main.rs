use std::{env, error::Error, fs, thread, time::Instant};

type Matrix = Vec<Vec<usize>>;

// количество различающихся символов двух строк
fn hamming(a: &[char], b: &[char]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

// последовательное вычисление всей матрицы
fn sequential(words: &[Vec<char>]) -> Matrix {
    let n = words.len();

    (0..n)
        .map(|i| (0..n).map(|j| hamming(&words[i], &words[j])).collect())
        .collect()
}

// параллельное вычисление матрицы по группам строк
fn parallel(words: &[Vec<char>], threads: usize) -> Matrix {
    let n = words.len();
    let workers = threads.min(n);

    thread::scope(|scope| {
        let mut handles = Vec::new();

        for worker in 0..workers {
            let start = worker * n / workers;
            let end = (worker + 1) * n / workers;

            handles.push(scope.spawn(move || {
                let rows: Matrix = (start..end)
                    .map(|i| {
                        (0..n)
                            .map(|j| hamming(&words[i], &words[j]))
                            .collect()
                    })
                    .collect();

                (start, rows)
            }));
        }

        let mut matrix = vec![vec![0; n]; n];

        for handle in handles {
            let (start, rows) = handle.join().unwrap();

            for (i, row) in rows.into_iter().enumerate() {
                matrix[start + i] = row;
            }
        }

        matrix
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        return Err("Использование: <файл> <число потоков>".into());
    }

    let threads: usize = args[2].parse()?;

    if threads == 0 {
        return Err("Число потоков должно быть больше нуля".into());
    }

    let text = fs::read_to_string(&args[1])?;
    let words: Vec<Vec<char>> =
        text.lines().map(|line| line.chars().collect()).collect();

    if words.is_empty() || words[0].is_empty() {
        return Err("Файл пуст или содержит пустую первую строку".into());
    }

    if words.iter().any(|w| w.len() != words[0].len()) {
        return Err("Все строки должны иметь одинаковую длину".into());
    }

    let start = Instant::now();
    let seq = sequential(&words);
    let seq_time = start.elapsed();

    let start = Instant::now();
    let par = parallel(&words, threads);
    let par_time = start.elapsed();

    println!("Строк: {}", words.len());
    println!("Длина строк: {}", words[0].len());
    println!("Потоков: {}", threads.min(words.len()));

    if words.len() <= 10 {
        println!("Матрица расстояний Хэмминга:");
        for row in &par {
            println!("{row:?}");
        }
    } else {
        println!("Матрица {}x{} вычислена", words.len(), words.len());
    }

    println!("Результаты совпадают: {}", seq == par);
    println!("Последовательно: {:.3} мс", seq_time.as_secs_f64() * 1000.0);
    println!("Параллельно: {:.3} мс", par_time.as_secs_f64() * 1000.0);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hamming_distance() {
        let a: Vec<char> = "кот".chars().collect();
        let b: Vec<char> = "код".chars().collect();

        assert_eq!(hamming(&a, &b), 1);
    }

    #[test]
    fn matrix_correctness() {
        let words: Vec<Vec<char>> = ["AAAA", "AAAT", "TTTT", "ATAT"]
            .iter()
            .map(|s| s.chars().collect())
            .collect();

        let expected = vec![
            vec![0, 1, 4, 2],
            vec![1, 0, 3, 1],
            vec![4, 3, 0, 2],
            vec![2, 1, 2, 0],
        ];

        assert_eq!(sequential(&words), expected);

        for threads in 1..=4 {
            assert_eq!(parallel(&words, threads), expected);
        }
    }
}