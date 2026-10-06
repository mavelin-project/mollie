use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
};

use lsp_types::{
    CompletionItem, CompletionItemKind, Contents, Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Hover, Location, MarkupContent, MarkupKind,
    Message, Uri,
};
use mollie_const::ConstantValue;
use mollie_index::Idx;
use mollie_typed_ast::{Expr, FunctionBody, TypedAST};
use mollie_typing::{
    Accessor, AdtKind, AdtRef, AdtVariantRef, DefinitionType, Diagnostic as TypeDiagnostic, FieldRef, FuncRef, ModuleId, ModuleItem, ModuleSpan, TraitRef,
    TyCtxt, Type, TypeRef,
};

use crate::analysis::{Analysis, Documents, Encoding, Project};

pub fn diagnostics(analysis: &Analysis) -> HashMap<Uri, Vec<Diagnostic>> {
    let tcx = &analysis.context.tcx;
    let mut result: HashMap<Uri, Vec<Diagnostic>> = analysis.files.values().map(|file| (file.uri.clone(), Vec::new())).collect();
    let location = |ModuleSpan(module, span): ModuleSpan| analysis.files.get(&module).map(|file| Location::new(file.uri.clone(), file.index.range(span)));

    let mut push = |location: Location, message: String, related: Vec<DiagnosticRelatedInformation>| {
        result.entry(location.uri.clone()).or_default().push(Diagnostic {
            range: location.range,
            severity: Some(DiagnosticSeverity::Error),
            source: Some(String::from("mollie")),
            message: Message::String(message),
            related_information: (!related.is_empty()).then_some(related),
            ..Diagnostic::default()
        });
    };

    for diagnostic in analysis.context.diagnostics.errors.values() {
        let Some(primary) = diagnostic.primary_span.and_then(location) else {
            continue;
        };

        push(primary, diagnostic.message(tcx), related(diagnostic, tcx, &location));
    }

    for (module, message, span) in &analysis.parse_errors {
        if let Some(location) = location(ModuleSpan(*module, *span)) {
            push(location, message.clone(), Vec::new());
        }
    }

    result
}

fn related(diagnostic: &TypeDiagnostic, tcx: &TyCtxt, location: &impl Fn(ModuleSpan) -> Option<Location>) -> Vec<DiagnosticRelatedInformation> {
    diagnostic
        .labels(tcx)
        .into_iter()
        .filter_map(|(span, message)| location(span).map(|location| DiagnosticRelatedInformation::new(location, message)))
        .collect()
}
