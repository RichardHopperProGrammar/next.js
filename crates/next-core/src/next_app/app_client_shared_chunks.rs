use anyhow::Result;
use tracing::Instrument;
use turbo_tasks::{ResolvedVc, Vc};
use turbopack_core::{
    chunk::{
        ChunkGroupResult, ChunkingContext, EvaluatableAssets, availability_info::AvailabilityInfo,
    },
    ident::AssetIdent,
    module_graph::{ModuleGraph, chunk_group_info::ChunkGroup},
    output::OutputAssets,
};

#[turbo_tasks::function]
pub async fn get_app_client_shared_chunk_group(
    ident: Vc<AssetIdent>,
    app_client_runtime_entries: Vc<EvaluatableAssets>,
    module_graph: Vc<ModuleGraph>,
    client_chunking_context: Vc<Box<dyn ChunkingContext>>,
) -> Result<Vc<ChunkGroupResult>> {
    if app_client_runtime_entries.await?.is_empty() {
        return Ok(ChunkGroupResult::empty());
    }

    let span = tracing::trace_span!("app client shared");
    let app_client_shared_chunk_group = async {
        client_chunking_context
            .evaluated_chunk_group(
                ident,
                ChunkGroup::Entry(
                    app_client_runtime_entries
                        .await?
                        .iter()
                        .map(|v| ResolvedVc::upcast(*v))
                        .collect(),
                ),
                module_graph,
                // The shared chunk group must stay shared across pages; page-specific HMR
                // chunks (e.g. client references) are routed through a separate page-specific
                // evaluated chunk group instead.
                OutputAssets::empty(),
                AvailabilityInfo::root(),
            )
            .to_resolved()
            .await
            .map(|r| *r)
    }
    .instrument(span)
    .await?;

    Ok(app_client_shared_chunk_group)
}

/// Creates a page-specific client components evaluated chunk group. This is
/// used to register a per-page HMR chunk list that owns the page's client
/// reference chunks (which are computed separately via `chunk_group(IsolatedMerged)`
/// calls and are not part of any other chunk group's module graph).
///
/// Returns `None` if there are no client references for this page (e.g. a route
/// handler without any client components).
#[turbo_tasks::function]
pub async fn get_app_client_components_chunk_group(
    ident: Vc<AssetIdent>,
    app_client_runtime_entries: Vc<EvaluatableAssets>,
    module_graph: Vc<ModuleGraph>,
    client_chunking_context: Vc<Box<dyn ChunkingContext>>,
    client_reference_chunks: Vc<OutputAssets>,
) -> Result<Vc<ChunkGroupResult>> {
    if client_reference_chunks.await?.is_empty() {
        return Ok(ChunkGroupResult::empty());
    }

    let span = tracing::trace_span!("app client components");
    let app_client_components_chunk_group = async {
        client_chunking_context
            .evaluated_chunk_group(
                ident,
                ChunkGroup::Entry(
                    app_client_runtime_entries
                        .await?
                        .iter()
                        .map(|v| ResolvedVc::upcast(*v))
                        .collect(),
                ),
                module_graph,
                client_reference_chunks,
                AvailabilityInfo::root(),
            )
            .to_resolved()
            .await
            .map(|r| *r)
    }
    .instrument(span)
    .await?;

    Ok(app_client_components_chunk_group)
}
