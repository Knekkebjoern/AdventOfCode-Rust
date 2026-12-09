use std::{
    fmt::Debug,
    fs::File,
    io::{BufRead, BufReader, Read},
    str::FromStr,
};

pub fn read_to_string(filename: String) -> Result<String, std::io::Error> {
    let file = File::open(filename)?;
    let mut reader = BufReader::new(file);
    let mut data = "".to_string();
    let _ = reader.read_to_string(&mut data);
    data = data.replace(['\n', '\r'], "");

    Ok(data)
}

pub fn read_parse<T>(filename: String) -> Result<Vec<T>, std::io::Error>
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut data = vec![];
    for line in reader.lines() {
        let line = line?;
        data.push(line.parse::<T>().unwrap());
    }

    Ok(data)
}
