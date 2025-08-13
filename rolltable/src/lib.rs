extern crate proc_macro;
extern crate rand;
extern crate syn;
extern crate quote;

use proc_macro::TokenStream;
use quote::quote;
use rand::distributions::{Distribution, Uniform};
use syn::{parse_macro_input, Attribute, Data, DeriveInput, Expr, Ident, Lit, Meta};

fn roll(count: usize, sides: usize) -> usize {
  let between = Uniform::new_inclusive(1, sides);
  let mut rng = rand::thread_rng();
  let mut sum = 0;
  for _ in 0..count {
    sum += between.sample(&mut rng);
  }
  sum
}

fn get_attr_value(attr_name: &str, attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        if !attr.path().is_ident(attr_name) {
            continue;
        }
        let Meta::NameValue(name_value) = &attr.meta else {
            panic!("expected NameValue for attribute");
        };
        let Expr::Lit(literal) = &name_value.value else {
            panic!("expected Lit for attribute value");
        };
        let Lit::Str(value) = &literal.lit else {
            panic!("expected Str for Lit type");
        };
        return Some(value.value());
    }
    None
}

struct EnumVariant {
    identifier: Ident,
    start: usize,
    end: usize,
}

#[proc_macro_derive(RollTable, attributes(dice,range))]
pub fn roll_table(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    dbg!(&input);
    let Some(dice) = get_attr_value("dice", &input.attrs) else {
        panic!(r#"need 'dice="xdy"' attribute on roll table"#);
    };
    dbg!(dice);
    let name = &input.ident;
    let variants: Vec<EnumVariant> = Vec::new();
    let Data::Enum(enum_) = input.data else {
        panic!("RollTable is only valid for Enum");
    };
    for variant in &enum_.variants {
        let Some(range) = get_attr_value("range", &variant.attrs) else {
            panic!(r#"need 'range="x-y"' or 'range="x"' attribute on roll table entry"#);
        };
        dbg!(range);
    }
    let expanded = quote! {
        impl #name {
            fn generate() -> #name {
                #name::Barbarian
            }
        }
    };

    TokenStream::from(expanded)
}
