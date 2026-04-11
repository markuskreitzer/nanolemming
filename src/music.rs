// Song data for nanolemming chiptune music.
//
// Each SongRow has 4 channels: [melody, harmony, bass, percussion]
// Each note is (midi_note, waveform, volume):
//   midi_note: 0=rest, 60=C4, 62=D4, 64=E4, 65=F4, 67=G4, 69=A4, 71=B4, etc.
//              255 = no change (hold previous note)
//   waveform:  0=square, 1=triangle, 2=noise, 3=pulse
//   volume:    0-255
//
// Rows play at 16th-note resolution (~140 BPM = ~9.3 rows/sec)

pub struct SongRow {
    pub notes: [(u8, u8, u8); 4], // (note, waveform, volume) per channel
}

const N: (u8, u8, u8) = (255, 0, 0); // No change
const R: (u8, u8, u8) = (0, 0, 0);   // Rest (silence)

// Percussion helpers
const KK: (u8, u8, u8) = (40, 2, 200); // Kick
const HH: (u8, u8, u8) = (80, 2, 100); // Hi-hat
const SN: (u8, u8, u8) = (60, 2, 160); // Snare

// Note helpers - melody (square wave)
const fn sq(note: u8, vol: u8) -> (u8, u8, u8) { (note, 0, vol) }
// Note helpers - bass (triangle wave)
const fn bs(note: u8, vol: u8) -> (u8, u8, u8) { (note, 1, vol) }
// Note helpers - harmony (pulse wave)
const fn pw(note: u8, vol: u8) -> (u8, u8, u8) { (note, 3, vol) }

// ============================================================
// TITLE SONG - Upbeat march, C major
// Inspired by the cheerful Lemmings style
// ============================================================
pub static TITLE_SONG: [SongRow; 64] = [
    // Bar 1: C major intro
    SongRow { notes: [sq(72, 200), pw(67, 120), bs(48, 180), KK] }, // C5, G4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 160), N,           N,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(69, 120), bs(48, 180), KK] }, // D5, A4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 200), N,           N,            SN] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 2
    SongRow { notes: [sq(77, 200), pw(72, 120), bs(53, 180), KK] }, // F5, C5, F3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 180), N,           N,            HH] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(69, 120), bs(52, 180), KK] }, // D5, A4, E3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 200), N,           N,            SN] }, // C5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 3: Rising phrase
    SongRow { notes: [sq(67, 200), pw(64, 120), bs(48, 180), KK] }, // G4, E4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 180), N,           N,            HH] }, // A4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(71, 200), pw(67, 120), bs(55, 180), KK] }, // B4, G4, G3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 200), N,           N,            SN] }, // C5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 4: Resolution
    SongRow { notes: [sq(74, 200), pw(69, 120), bs(53, 180), KK] }, // D5, A4, F3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 180), N,           N,            HH] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(77, 200), pw(72, 120), bs(55, 180), KK] }, // F5, C5, G3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(79, 220), N,           N,            SN] }, // G5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 5: Descending (repeat territory)
    SongRow { notes: [sq(79, 200), pw(72, 140), bs(48, 180), KK] }, // G5, C5, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(77, 180), N,           N,            HH] }, // F5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 200), pw(69, 120), bs(52, 180), KK] }, // E5, A4, E3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 180), N,           N,            SN] }, // D5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 6
    SongRow { notes: [sq(72, 200), pw(67, 120), bs(53, 180), KK] }, // C5, G4, F3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(71, 160), N,           N,            HH] }, // B4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 200), pw(64, 120), bs(55, 180), KK] }, // A4, E4, G3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(67, 180), N,           N,            SN] }, // G4
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 7: Build up
    SongRow { notes: [sq(64, 200), pw(60, 120), bs(48, 180), KK] }, // E4, C4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(67, 200), N,           N,            HH] }, // G4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 200), pw(64, 120), bs(52, 180), KK] }, // A4, E4, E3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(71, 200), N,           N,            SN] }, // B4
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 8: Final resolution
    SongRow { notes: [sq(72, 220), pw(67, 140), bs(48, 200), KK] }, // C5, G4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 180), pw(64, 120), bs(48, 160), KK] }, // C5, E4, C3
    SongRow { notes: [N,           N,           N,            SN] },
    SongRow { notes: [R,           R,           R,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
];

// ============================================================
// GAMEPLAY SONG - More energetic, G major
// ============================================================
pub static GAMEPLAY_SONG: [SongRow; 64] = [
    // Bar 1: Bouncy G major
    SongRow { notes: [sq(67, 200), pw(71, 120), bs(43, 180), KK] }, // G4, B4, G2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(71, 160), N,           N,            HH] }, // B4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(67, 120), bs(47, 180), KK] }, // D5, G4, B2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(71, 180), N,           N,            SN] }, // B4
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 2
    SongRow { notes: [sq(72, 200), pw(69, 120), bs(48, 180), KK] }, // C5, A4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 180), N,           N,            HH] }, // D5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 200), pw(71, 120), bs(50, 180), KK] }, // E5, B4, D3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), N,           N,            SN] }, // D5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 3: Playful leap
    SongRow { notes: [sq(79, 220), pw(74, 140), bs(43, 180), KK] }, // G5, D5, G2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 180), N,           N,            HH] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(71, 120), bs(47, 180), KK] }, // D5, B4, B2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 180), N,           N,            SN] }, // C5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 4
    SongRow { notes: [sq(71, 200), pw(67, 120), bs(50, 180), KK] }, // B4, G4, D3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 160), N,           N,            HH] }, // A4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(67, 200), pw(64, 120), bs(43, 180), KK] }, // G4, E4, G2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 180), N,           N,            SN] }, // A4
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 5: Second phrase
    SongRow { notes: [sq(71, 200), pw(67, 120), bs(43, 180), KK] }, // B4, G4, G2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 160), N,           N,            HH] }, // C5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(69, 120), bs(45, 180), KK] }, // D5, A4, A2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 200), N,           N,            SN] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 6
    SongRow { notes: [sq(79, 220), pw(74, 140), bs(47, 180), KK] }, // G5, D5, B2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(76, 180), N,           N,            HH] }, // E5
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(74, 200), pw(71, 120), bs(48, 180), KK] }, // D5, B4, C3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(72, 180), N,           N,            SN] }, // C5
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 7: Wind down
    SongRow { notes: [sq(71, 200), pw(67, 120), bs(50, 180), KK] }, // B4, G4, D3
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(69, 160), N,           N,            HH] }, // A4
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(67, 200), pw(64, 120), bs(47, 180), KK] }, // G4, E4, B2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(66, 180), N,           N,            SN] }, // F#4
    SongRow { notes: [N,           N,           N,            HH] },
    // Bar 8: Resolve to G
    SongRow { notes: [sq(67, 220), pw(71, 140), bs(43, 200), KK] }, // G4, B4, G2
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
    SongRow { notes: [sq(67, 180), pw(71, 120), bs(43, 160), KK] }, // G4, B4, G2
    SongRow { notes: [N,           N,           N,            SN] },
    SongRow { notes: [R,           R,           R,            HH] },
    SongRow { notes: [N,           N,           N,            HH] },
];

// ============================================================
// DREAMSCAPE SONG - Gentle, ethereal, A minor
// ============================================================
pub static DREAM_SONG: [SongRow; 64] = [
    // Bar 1: Gentle Am arpeggio
    SongRow { notes: [sq(69, 160), pw(64, 100), bs(45, 150), R]   }, // A4, E4, A2
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(72, 150), N,           N,            R]   }, // C5
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(76, 140), N,           N,            R]   }, // E5
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 2
    SongRow { notes: [sq(74, 160), pw(67, 100), bs(48, 150), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(72, 150), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 140), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 3
    SongRow { notes: [sq(67, 170), pw(64, 110), bs(43, 150), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 160), pw(67, 100), bs(45, 150), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(71, 150), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 4
    SongRow { notes: [sq(72, 180), pw(64, 120), bs(48, 160), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(71, 150), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 140), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 5
    SongRow { notes: [sq(64, 150), pw(60, 100), bs(45, 150), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(67, 140), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 130), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 6
    SongRow { notes: [sq(72, 160), pw(67, 110), bs(48, 150), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(71, 150), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 140), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 7
    SongRow { notes: [sq(67, 140), pw(64, 90),  bs(43, 140), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(64, 130), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(67, 120), N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    // Bar 8
    SongRow { notes: [sq(69, 170), pw(64, 120), bs(45, 160), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [N,           N,           N,            R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [sq(69, 120), pw(64, 80),  bs(45, 120), R]   },
    SongRow { notes: [N,           N,           N,            HH]  },
    SongRow { notes: [R,           R,           R,            R]   },
    SongRow { notes: [N,           N,           N,            R]   },
];
