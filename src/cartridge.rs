pub struct Cartridge {
    pub data: Vec<u8>,
}

impl Cartridge {
    pub fn load(path: &str) -> Result<Self, std::io::Error> {
        let data = std::fs::read(path)?;
        Ok(Cartridge { data })
    }

    #[allow(dead_code)]
    pub fn title(&self) -> String {
        // 0x134–0x143 is the game title in ASCII
        let bytes = &self.data[0x134..0x144];
        bytes
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as char)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn rom() -> Cartridge {
        let mut data = vec![0u8; 0x200];
        // write "TETRIS" into title bytes
        for (i, b) in b"TETRIS".iter().enumerate() {
            data[0x134 + i] = *b;
        }
        data[0x143] = 0x80; // GBC compatible
        data[0x147] = 0x00; // ROM only, no MBC
        data[0x148] = 0x00; // 32KB

        // compute valid header checksum
        let checksum = data[0x134..0x14D]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_sub(b).wrapping_sub(1));
        data[0x14D] = checksum;

        Cartridge { data }
    }

    #[rstest]
    fn test_title(rom: Cartridge) {
        assert_eq!(rom.title(), "TETRIS");
    }
}
