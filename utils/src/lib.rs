use std::env;
use std::fmt::Debug;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::str::FromStr;

pub fn input_path(name: &str) -> PathBuf {
    let base = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| env::current_dir().expect("couldn't get current directory"));
    base.join("src").join("files").join(name)
}

pub fn read_as_single(name: &str) -> String {
    let path = input_path(name);
    read_to_string(&path).unwrap_or_else(|why| panic!("couldn't read {}: {}", path.display(), why))
}

pub fn read_as_lines<T>(name: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    read_as_single(name)
        .lines()
        .map(|s| s.parse::<T>().unwrap())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_single() {
        assert_eq!(read_as_single("sample.txt"), "1\n2\n3\n");
    }

    #[test]
    fn reads_lines() {
        let numbers: Vec<i32> = read_as_lines("sample.txt");
        assert_eq!(numbers, vec![1, 2, 3]);
    }
}
