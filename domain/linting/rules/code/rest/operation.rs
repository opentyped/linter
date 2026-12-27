//! Parse the method and body types from utoipa's token groups, independent of formatting.
use super::body::Body;
use proc_macro2::TokenTree;
use syn::{
    Attribute, Ident, LitInt, Result, Token,
    ext::IdentExt as _,
    parenthesized,
    parse::{Parse, ParseStream},
};

pub(super) struct Operation {
    pub methods: Vec<String>,
    pub bodies: Vec<(&'static str, Body)>,
    bodyless: bool,
}

pub(super) fn annotated(attr: &Attribute) -> bool {
    let parts = &attr.path().segments;
    parts.len() == 2 && parts[0].ident == "utoipa" && parts[1].ident == "path"
}

pub(super) fn method(key: &str) -> bool {
    matches!(
        key,
        "get" | "put" | "post" | "delete" | "patch" | "head" | "options" | "trace" | "connect"
    )
}

impl Parse for Operation {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut op = Self { methods: Vec::new(), bodies: Vec::new(), bodyless: false };
        while !input.is_empty() {
            let key = input.call(Ident::parse_any)?.to_string();
            match key.as_str() {
                "request_body" => op.request(input)?,
                "responses" => op.responses(input)?,
                name if method(name) => op.methods.push(key),
                _ => skip(input)?,
            }
            comma(input)?;
        }
        if op.methods.is_empty() {
            return Err(input.error("expected an explicit HTTP method"));
        }
        Ok(op)
    }
}

impl Operation {
    pub(super) fn compare(
        &self,
        output: &syn::ReturnType,
        wrapper: &str,
    ) -> std::result::Result<(), String> {
        let Some(actual) = super::body::returned(output, wrapper)? else { return Ok(()) };
        let mut responses = self.bodies.iter().filter(|(role, _)| *role == "response").peekable();
        if self.bodyless || responses.peek().is_none() {
            return Err("needs an explicit body for every 2xx response".into());
        }
        for (_, body) in responses {
            let expected = body
                .shape
                .as_ref()
                .ok_or_else(|| format!("unsupported generic response `{}`", body.name))?;
            if expected != &actual {
                return Err(format!("returns `{actual}` but documents `{expected}`"));
            }
        }
        Ok(())
    }

    fn request(&mut self, input: ParseStream) -> Result<()> {
        if input.peek(Token![=]) {
            self.bodies.push(("request", Body::annotation(input)?));
        } else {
            let fields;
            parenthesized!(fields in input);
            let (_, ty) = fields_of(&fields)?;
            self.bodies.push((
                "request",
                ty.ok_or_else(|| fields.error("expected request content type"))?,
            ));
        }
        Ok(())
    }

    fn responses(&mut self, input: ParseStream) -> Result<()> {
        let entries;
        parenthesized!(entries in input);
        while !entries.is_empty() {
            if entries.peek(syn::token::Paren) {
                let fields;
                parenthesized!(fields in entries);
                let (success, ty) = fields_of(&fields)?;
                match (success, ty) {
                    (true, Some(ty)) => self.bodies.push(("response", ty)),
                    (true, None) => self.bodyless = true,
                    _ => (),
                }
            } else {
                // Shared IntoResponses implementations own their own errors.
                skip(&entries)?;
            }
            comma(&entries)?;
        }
        Ok(())
    }
}

fn fields_of(input: ParseStream) -> Result<(bool, Option<Body>)> {
    let mut success = false;
    let mut ty = None;
    while !input.is_empty() {
        match input.call(Ident::parse_any)?.to_string().as_str() {
            "body" | "content" => ty = Some(Body::annotation(input)?),
            "status" => {
                input.parse::<Token![=]>()?;
                let status = input.parse::<LitInt>()?.base10_parse::<u16>()?;
                success = (200..300).contains(&status);
            }
            _ => skip(input)?,
        }
        comma(input)?;
    }
    Ok((success, ty))
}

fn skip(input: ParseStream) -> Result<()> {
    while !input.is_empty() && !input.peek(Token![,]) {
        input.parse::<TokenTree>()?;
    }
    Ok(())
}

fn comma(input: ParseStream) -> Result<()> {
    if !input.is_empty() {
        input.parse::<Token![,]>()?;
    }
    Ok(())
}
