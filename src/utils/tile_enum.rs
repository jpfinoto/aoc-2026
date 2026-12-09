/// Declares an enum whose variants map one-to-one to characters
macro_rules! tile_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($variant:ident => $ch:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $($variant),+
        }

        impl TryFrom<char> for $name {
            type Error = &'static str;

            fn try_from(value: char) -> Result<Self, Self::Error> {
                match value {
                    $($ch => Ok($name::$variant),)+
                    _ => Err("Invalid tile character"),
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let c = match self {
                    $($name::$variant => $ch,)+
                };
                write!(f, "{}", c)
            }
        }
    };
}

pub(crate) use tile_enum;
