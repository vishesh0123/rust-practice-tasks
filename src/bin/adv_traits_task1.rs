use std::convert::Infallible;

fn main() {
    let data = vec![
        "string1".to_string(),
        "string2".to_string(),
        "string3".to_string(),
    ];
    let fl = FileLines::new(&data);
    let range = NumberRange::new(-8..15);

    let res1 = drain_source(fl);
    let res2 = drain_source(range);
    println!("res 1 : {:?}", res1);
    println!("res 2 : {:?}", res2);
}

pub trait DataSource {
    type Item;
    type Error;
    fn source_name(&self) -> &str;
    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error>;
}

#[allow(dead_code)]
pub struct FileLines<'a> {
    content: &'a [String],
    _iter: std::slice::Iter<'a, String>,
}

impl<'a> FileLines<'a> {
    fn new(content: &'a [String]) -> Self {
        Self {
            content,
            _iter: content.iter(),
        }
    }
}

impl<'a> DataSource for FileLines<'a> {
    type Item = String;
    type Error = std::io::Error;

    fn source_name(&self) -> &str {
        "FileSource"
    }

    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error> {
        let Some(next) = self._iter.next() else {
            return Ok(None);
        };
        Ok(Some(next.clone()))
    }
}

struct NumberRange {
    range: std::ops::Range<i32>,
}

impl NumberRange {
    fn new(range: std::ops::Range<i32>) -> Self {
        Self { range }
    }
}

impl DataSource for NumberRange {
    type Item = i32;
    type Error = Infallible;

    fn source_name(&self) -> &str {
        "NumberRange"
    }

    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error> {
        let Some(next) = self.range.next() else {
            return Ok(None);
        };
        Ok(Some(next))
    }
}

fn drain_source<S: DataSource>(mut source: S) -> Result<Vec<S::Item>, S::Error> {
    let mut data = Vec::<S::Item>::new();
    while let Some(res) = source.fetch_next()? {
        data.push(res);
    }
    Ok(data)
}
