//! The rows of the table of sheets: the texts of one sheet, and what is known about the sheet from them. Read here and nowhere in
//! the reader.
//! Provenance: original code; the format is in ../README.md.

/// Between two texts of one sheet that stand apart from each other.
pub const APART: &str = " ¦ ";

/// Where a text stands, seen from the ones before it in its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    First,
    Below,
    Above,
    Behind,
}

/// How sure the sheet is of a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Sure,
    /// It is the likely answer, and a person has to look at it.
    Marked,
    /// Nobody can say it from these texts.
    Asked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

/// One thing that is known about a sheet. None in a fact: a `?`, nobody can say it.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Unit(Option<Unit>),
    /// So much on the paper for so much of the part.
    Scale(Option<[f64; 2]>),
    /// The sheet says that it must not be measured.
    NoScale,
    /// `first` or `third`.
    Projection(Option<String>),
    Thick(Option<f64>),
    /// What stands there is not the thickness of the part.
    NoThick,
    /// A general tolerance: for which sizes, and its limits.
    Tol(String, [f64; 2]),
    Standard(String),
    /// A general tolerance that nobody can take.
    NoTol,
    /// How often the size or thread with this text is there.
    Count(Option<u32>, String),
    /// Several parts on the sheet, or one.
    Parts(bool),
    /// So many sheets belong together.
    Sheets(Option<u32>),
    /// These sizes and no others, each without a mark.
    Sizes(Vec<f64>),
}

impl Fact {
    pub fn is_open(&self) -> bool {
        matches!(
            self,
            Self::Unit(None)
                | Self::Scale(None)
                | Self::Projection(None)
                | Self::Thick(None)
                | Self::NoTol
                | Self::Count(None, _)
                | Self::Sheets(None)
        )
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    /// Groups of texts that stand apart; in a group, each text with its place.
    pub texts: Vec<Vec<(Place, String)>>,
    /// The texts as they are written in the table: the name of the row in the list of known faults.
    pub written: String,
    /// Each fact as it is written, and what it is.
    pub facts: Vec<(String, Fact)>,
    pub level: Level,
    pub why: String,
    pub file: String,
    pub line: usize,
}

impl Row {
    /// `unit.txt:12`
    pub fn name(&self) -> String {
        format!("{}:{}", self.file, self.line)
    }

    /// The table has one line for each file: its name without the ending.
    pub fn kind(&self) -> &str {
        self.file.trim_end_matches(".txt")
    }

    /// A fact with a `?` is always a question. The others have the level of the row, and are sure in a row of questions. Which
    /// sizes there are is always sure: the row says of each that it has no mark.
    pub fn level_of(&self, fact: &Fact) -> Level {
        match (fact, fact.is_open(), self.level) {
            (_, true, _) => Level::Asked,
            (Fact::Sizes(_), ..) | (_, false, Level::Asked) => Level::Sure,
            (_, false, level) => level,
        }
    }
}

/// The lines of a file that say something, with their numbers.
pub fn lines(file: &str) -> impl Iterator<Item = (usize, &str)> {
    let all = file.lines().enumerate().map(|(i, l)| (i + 1, l.trim()));
    all.filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
}

/// `.250`, `0,5`, `1/4`, `40`
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if let Some((over, under)) = text.split_once('/') {
        let (over, under) = (over.parse::<f64>().ok()?, under.parse::<f64>().ok()?);
        return (under != 0.0).then(|| over / under);
    }
    let has_digit = text.contains(|c: char| c.is_ascii_digit());
    let is_plain = text
        .chars()
        .all(|c| c.is_ascii_digit() || c == '.' || c == '-');
    (has_digit && is_plain).then(|| text.parse().ok()).flatten()
}

fn group(text: &str) -> Result<Vec<(Place, String)>, String> {
    let mut out = Vec::new();
    for (i, piece) in text.split(" // ").enumerate() {
        let (place, rest) = match piece.split_once(' ') {
            _ if i == 0 => (Place::First, piece),
            Some(("below", rest)) => (Place::Below, rest),
            Some(("above", rest)) => (Place::Above, rest),
            Some(("behind", rest)) => (Place::Behind, rest),
            _ => return Err(format!("\"{piece}\": below, above or behind")),
        };
        if rest.trim().is_empty() {
            return Err("an empty text".into());
        }
        out.push((place, rest.trim().to_string()));
    }
    Ok(out)
}

fn limits(words: &[&str]) -> Option<[f64; 2]> {
    match words {
        [upper, lower] => Some([number(upper)?, number(lower)?]),
        _ => None,
    }
}

fn scale(word: &str) -> Option<[f64; 2]> {
    let (paper, part) = word.split_once(':')?;
    Some([number(paper)?, number(part)?])
}

fn fact(text: &str) -> Result<Fact, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let wrong = || format!("\"{text}\" is no fact");
    Ok(match words[..] {
        ["unit", "?"] => Fact::Unit(None),
        ["unit", "mm"] => Fact::Unit(Some(Unit::Mm)),
        ["unit", "inch"] => Fact::Unit(Some(Unit::Inch)),
        ["scale", "?"] => Fact::Scale(None),
        ["scale", "none"] => Fact::NoScale,
        ["scale", said] => Fact::Scale(Some(scale(said).ok_or_else(wrong)?)),
        ["projection", "?"] => Fact::Projection(None),
        ["projection", way @ ("first" | "third")] => Fact::Projection(Some(way.into())),
        ["thick", "?"] => Fact::Thick(None),
        ["thick", "-"] => Fact::NoThick,
        ["thick", value] => Fact::Thick(Some(number(value).ok_or_else(wrong)?)),
        ["tol", "?"] => Fact::NoTol,
        ["tol", of, ref both @ ..] => Fact::Tol(of.into(), limits(both).ok_or_else(wrong)?),
        ["standard", name] => Fact::Standard(name.into()),
        ["count", "?", of] => Fact::Count(None, of.into()),
        ["count", n, of] => Fact::Count(Some(n.parse().map_err(|_| wrong())?), of.into()),
        ["parts", "several"] => Fact::Parts(true),
        ["parts", "one"] => Fact::Parts(false),
        ["sheets", "?"] => Fact::Sheets(None),
        ["sheets", n] => Fact::Sheets(Some(n.parse().map_err(|_| wrong())?)),
        ["sizes", "-"] => Fact::Sizes(Vec::new()),
        ["sizes", ref all @ ..] if !all.is_empty() => {
            let all: Option<Vec<f64>> = all.iter().map(|v| number(v)).collect();
            Fact::Sizes(all.ok_or_else(wrong)?)
        }
        _ => return Err(wrong()),
    })
}

/// One line of the table: `texts | what is known | how sure | why`.
pub fn row(text: &str, file: &str, line: usize) -> Result<Row, String> {
    let cells: Vec<&str> = text.split(" | ").map(str::trim).collect();
    let [texts, facts, level, why] = cells[..] else {
        return Err(format!("{} cells, and not 4", cells.len()));
    };
    let level = match level {
        "sure" => Level::Sure,
        "marked" => Level::Marked,
        "asked" => Level::Asked,
        other => return Err(format!("\"{other}\": sure, marked or asked")),
    };
    let facts: Result<Vec<_>, String> = facts
        .split(" + ")
        .map(|f| Ok((f.to_string(), fact(f)?)))
        .collect();
    let facts = facts?;
    let open = facts.iter().any(|(_, f)| f.is_open());
    if open != (level == Level::Asked) {
        return Err("a row is `asked` when one of its facts is a `?`, and only then".into());
    }
    if why.is_empty() {
        return Err("no reason".into());
    }
    let groups: Result<Vec<_>, String> = texts.split(APART).map(group).collect();
    Ok(Row {
        texts: groups?,
        written: texts.to_string(),
        facts,
        level,
        why: why.to_string(),
        file: file.to_string(),
        line,
    })
}
