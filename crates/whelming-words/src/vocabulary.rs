use std::collections::BTreeSet;

///
/// Every character the model knows, each with a number.
///
/// Built from the words themselves, so they can be in
/// any alphabet. The words "emma" and "ava" give:
///
/// ```text
/// index      0  1  2  3  4
/// character  .  a  e  m  v
/// ```
///
/// Here `.` stands for [`BOUNDARY`]. It isn't a
/// character, so a word can still contain a `.` of
/// its own.
///
#[derive(Debug)]
pub(crate) struct Vocabulary {
    /// In order and without repeats, so a character can be found by binary search
    chars: Box<[char]>,
}

/// The index that marks both ends of a word, as `.` does in makemore
pub(crate) const BOUNDARY: f32 = 0.0;

impl Vocabulary {
    pub(crate) fn new(words: &[&str]) -> Self {
        let chars: BTreeSet<_> = words.iter().flat_map(|word| word.chars()).collect();

        Self {
            chars: chars.into_iter().collect(),
        }
    }

    /// How many indices there are, with [`BOUNDARY`] as one of them
    pub(crate) fn size(&self) -> usize {
        self.chars.len() + 1
    }

    ///
    /// The index of a character, as `stoi` gives in
    /// makemore.
    ///
    /// Gives `None` for a character that wasn't in the
    /// words, or is past the first 65,535.
    ///
    pub(crate) fn index(&self, char: char) -> Option<f32> {
        let position = self.chars.binary_search(&char).ok()?;
        let index = u16::try_from(position + 1).ok()?;

        Some(index.into())
    }

    ///
    /// The character at an index, as `itos` gives in
    /// makemore.
    ///
    /// Gives `None` for [`BOUNDARY`], or an index past
    /// the last character.
    ///
    pub(crate) fn char(&self, index: f32) -> Option<char> {
        let mut chars = self.chars.iter().copied();
        chars.find(|&char| self.index(char) == Some(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index() {
        let vocabulary = Vocabulary::new(&["emma", "ava"]);

        assert_eq!(
            ['a', 'e', 'm', 'v'].map(|char| vocabulary.index(char)),
            [Some(1.0), Some(2.0), Some(3.0), Some(4.0)],
            "characters are numbered in order, after the boundary"
        );
        assert_eq!(
            vocabulary.index('z'),
            None,
            "a character that isn't in the words has no index"
        );
    }

    #[test]
    fn char() {
        let vocabulary = Vocabulary::new(&["emma", "ava"]);

        assert_eq!(
            [1.0, 2.0, 3.0, 4.0].map(|index| vocabulary.char(index)),
            [Some('a'), Some('e'), Some('m'), Some('v')],
            "each index gives back its character"
        );
        assert_eq!(
            [BOUNDARY, 5.0].map(|index| vocabulary.char(index)),
            [None, None],
            "the boundary isn't a character, and there are only 4"
        );
    }

    #[test]
    fn size() {
        assert_eq!(
            Vocabulary::new(&["emma", "ava"]).size(),
            5,
            "4 characters and the boundary"
        );
    }

    #[test]
    fn any_character() {
        let vocabulary = Vocabulary::new(&["Zoë St. James"]);

        for char in "Zoë St. James".chars() {
            assert!(
                vocabulary.index(char).is_some_and(|index| index > BOUNDARY),
                "{char:?} has an index of its own"
            );
        }
    }
}
