// Key names and utilities.
//
// They keypad is a reconfigurable grid of 
// 4x4 characters, and they can be used for any purpose.
// However we expect that several apps will want to use
// the buttons in similar ways, so the buttons will be
// marked with common uses.
//
// This library contains utilities to find these common
// uses.
//
// Key grid viewed by their index in the keys array:
// 0 1 2 3
// 4 5 6 7
// 8 9 10 11
// 12 13 14 15
//
// The left 3x4 chunk of the grid imitates a
// phone keypad:
// 1 2 3
// 4 5 6
// 7 8 9
// < 0 >
// where the buttons beside 0 represent BACK and FORWARD
pub const KEY_BACK: usize = 12;
pub const KEY_FORWARD: usize = 14;
pub const fn key_id_to_num(idx: usize) -> Option<usize> {
    Some(match idx {
        0 => 1,
        1 => 2,
        2 => 3,

        4 => 4,
        5 => 5,
        6 => 6,

        8 =>  7,
        9 =>  8,
        10 => 9,
        13 => 0,
        _ => { return None; }
    })
}

// We overlay arrows on the 5,8,9,10 buttons,
// similar to the WASD cluster on a keyboard.
pub const KEY_UP: usize = 5;
pub const KEY_LEFT: usize = 8;
pub const KEY_DOWN: usize = 9;
pub const KEY_RIGHT: usize = 10;
