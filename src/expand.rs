use cipher::Block;
use cipher::consts::U16;

pub(super) type Aes128RoundKeys = [Block<U16>; 11];
pub(super) type Aes192RoundKeys = [Block<U16>; 13];
pub(super) type Aes256RoundKeys = [Block<U16>; 15];
