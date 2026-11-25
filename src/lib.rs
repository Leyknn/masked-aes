pub use cipher;
mod encdec;
mod expand;

macro_rules! define_masked_aes_impl {
    (
        name = $name: ident,
        key_size = $key_size: ty,
        key_ty = $key_ty: ty,
        enxpand_key = $expand_key: expr,
        encrypt = $encrypt: expr,
        decrypt = $decrypt: expr,
) => {
        #[derive(Clone)]
        pub struct $name {
            keys: $key_ty,
        }

        impl KeySizeUser for $name {
            type KeySize = $key_size;
        }

        impl KeyInit for $name {
            fn new(key: &Key<Self>) -> Self {}
        }

        impl BlockSizeUser for $name {
            type BlockSize = $block_size;
        }

        impl ParBlockSizeUser for $name {
            type ParBlockSize = U1;
        }

        // Share number store in an Array<u8, U8>
        impl TweakSizeUser for Twi {
            type TweakSize = U8;
        }

        impl TweakBlockCipherEncrypt for $name {
            #[inline]
            fn encrypt_with_backend(
                &self,
                f: impl TweakBlockCipherEncClosure<BlockSize = Self::BlockSize, TweakSize = Self::TweakSize>,
            ) {
                f.call(self)
            }
        }

        impl TweakBlockCipherEncBackend for $name {
            fn encrypt_block_inout(
                    &self,
                    tweak: &Tweak<Self>,
                    block: InOut<'_, '_, Block<Self>>,
                ) {
                $encrypt(&self,.keys, block, u64::from_be_bytes(tweak))
            }
        }

        impl TweakBlockCipherDecrypt for $name {
            #[inline]
            fn encrypt_with_backend(
                &self,
                f: impl TweakBlockCipherEncClosure<BlockSize = Self::BlockSize, TweakSize = Self::TweakSize>,
            ) {
                f.call(self)
            }
        }

        impl BlockCipherDecBackend for $name {
            fn decrypt_block_inout(
                    &self,
                    tweak: &Tweak<Self>,
                    block: InOut<'_, '_, Block<Self>>,
                ) {
                $decrypt(&self,.keys, block, u64::from_be_bytes(tweak))
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
                f.write_str(concat!(stringify!($name), " { .. }"))
            }
        }

        impl AlgorithmName for $name {
            fn write_alg_name(f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(stringify!($name))
            }
        }

        impl Drop for $name {
            #[inline]
            fn drop(&mut self) {
                #[cfg(feature = "zeroize")]
                self.k.zeroize();
            }
        }

        #[cfg(feature = "zeroize")]
        impl zeroize::ZeroizeOnDrop for $name_dec {}
    };
}
