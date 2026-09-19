//! Native Oxc frontend. Emitted code exists only in memory on execution workers.
use oxc::{
    allocator::Allocator,
    codegen::Codegen,
    diagnostics::OxcDiagnostic,
    parser::Parser,
    semantic::SemanticBuilder,
    span::SourceType,
    transformer::{TransformOptions, Transformer},
};
use std::path::Path;

fn diagnostics(errors: &[OxcDiagnostic], source: &str, name: &str) -> Result<(), String> {
    if errors.is_empty() {
        return Ok(());
    }
    Err(errors
        .iter()
        .take(8)
        .map(|error| {
            let offset = error
                .labels
                .first()
                .map_or(0, |label| label.offset() as usize)
                .min(source.len());
            let offset = (0..=offset)
                .rev()
                .find(|i| source.is_char_boundary(*i))
                .unwrap_or(0);
            let prefix = &source[..offset];
            let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
            let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
            format!("{name}:{line}:{column}: {error}")
        })
        .collect::<Vec<_>>()
        .join("\n"))
}
pub fn compile(source: &str, name: &str) -> Result<String, String> {
    if source.len() > 1_000_000 {
        return Err("TypeScript source exceeds 1 MB".into());
    }
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    diagnostics(&parsed.diagnostics, source, name)?;
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new()
        .with_excess_capacity(2.)
        .with_enum_eval(true)
        .build(&program);
    diagnostics(&semantic.diagnostics, source, name)?;
    let mut options = TransformOptions::default();
    options.typescript.only_remove_type_imports = true;
    let transformed = Transformer::new(&allocator, Path::new(name), &options)
        .build_with_scoping(semantic.semantic.into_scoping(), &mut program);
    diagnostics(&transformed.diagnostics, source, name)?;
    // The host uses local CommonJS modules; type-only imports can leave an empty export.
    program.body.retain(|statement| {
        !matches!(statement, oxc::ast::ast::Statement::ExportNamedDeclaration(decl)
        if decl.specifiers.is_empty())
    });
    if program.body.iter().any(|s| s.is_module_declaration()) {
        return Err(format!(
            "{name}: Runtime imports/exports use require('./module.ts') and module.exports; type-only imports are supported"
        ));
    }
    Ok(Codegen::new().build(&program).code)
}
