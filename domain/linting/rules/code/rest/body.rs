//! Keep the naming convention independent of the wire shape.
use syn::{
    GenericArgument, Ident, PathArguments, PathSegment, ReturnType, Token, Type, parenthesized,
    parse::ParseStream,
};

pub(super) struct Body {
    pub name: String,
    pub shape: Option<String>,
}

impl Body {
    pub(super) fn annotation(input: ParseStream) -> syn::Result<Self> {
        input.parse::<Token![=]>()?;
        if input.peek(Ident) && input.peek2(syn::token::Paren) {
            let wrapper = input.parse::<Ident>()?;
            if wrapper != "inline" {
                return Err(input.error("expected inline(Type)"));
            }
            let content;
            parenthesized!(content in input);
            return Self::parse(&content.parse()?);
        }
        Self::parse(&input.parse()?)
    }

    fn parse(ty: &Type) -> syn::Result<Self> {
        match ty {
            Type::Reference(r) => Self::parse(&r.elem),
            Type::Group(g) => Self::parse(&g.elem),
            Type::Paren(p) => Self::parse(&p.elem),
            Type::Slice(s) => Ok(Self::parse(&s.elem)?.wrap("Vec")),
            Type::Path(p) => {
                Self::named(p.path.segments.last().ok_or_else(|| {
                    syn::Error::new(proc_macro2::Span::call_site(), "expected type")
                })?)
            }
            _ => Err(syn::Error::new(proc_macro2::Span::call_site(), "expected a named body type")),
        }
    }

    fn named(part: &PathSegment) -> syn::Result<Self> {
        let name = part.ident.to_string();
        if matches!(name.as_str(), "Option" | "Vec" | "Box")
            && let Some(inner) = payload(part)
        {
            return Ok(Self::parse(inner)?.wrap(&name));
        }
        let shape = matches!(part.arguments, PathArguments::None).then(|| name.clone());
        Ok(Self { name, shape })
    }

    fn wrap(mut self, wrapper: &str) -> Self {
        self.shape = self.shape.map(|inner| match wrapper {
            "Vec" => format!("[{inner}]"),
            "Option" => format!("Option<{inner}>"),
            _ => inner,
        });
        self
    }
}

fn payload(part: &PathSegment) -> Option<&Type> {
    let PathArguments::AngleBracketed(args) = &part.arguments else { return None };
    match args.args.first()? {
        GenericArgument::Type(inner) if args.args.len() == 1 => Some(inner),
        _ => None,
    }
}

pub(super) fn returned(output: &ReturnType, wrapper: &str) -> Result<Option<String>, String> {
    let ReturnType::Type(_, ty) = output else { return Ok(None) };
    let mut ty = ty.as_ref();
    while let Type::Paren(p) = ty {
        ty = &p.elem;
    }
    let Type::Path(path) = ty else { return Ok(None) };
    let Some(part) = path.path.segments.last().filter(|p| p.ident == wrapper) else {
        return Ok(None);
    };
    let inner = payload(part).ok_or_else(|| format!("expected {wrapper}<T>"))?;
    let body = Body::parse(inner).map_err(|e| e.to_string())?;
    body.shape.map(Some).ok_or_else(|| format!("unsupported generic payload `{}`", body.name))
}
