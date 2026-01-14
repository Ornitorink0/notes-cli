use anyhow::Result;
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use qdrant_client::qdrant::SearchResponse;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, DeletePointsBuilder, Distance, PointId, PointStruct,
    SearchPointsBuilder, SparseVectorParamsBuilder, SparseVectorsConfigBuilder,
    UpsertPointsBuilder, VectorParamsBuilder, VectorsConfig, vectors_config::Config,
};
use qdrant_client::Qdrant;
use serde_json::Value;
use std::collections::HashMap;
use std::env;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Document {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub category: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Document {
    pub fn new(title: String, content: String, category: String) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: Uuid::new_v4(),
            title,
            content,
            category,
            created_at: now,
            updated_at: now,
        }
    }
}

pub fn create_client() -> Result<Qdrant> {
    let endpoint = env::var("QDRANT_CLUSTER_ENDPOINT")
        .unwrap_or_else(|_| panic!("Set QDRANT_CLUSTER_ENDPOINT env variable"));
    let port = env::var("QDRANT_CLUSTER_PORT")
        .unwrap_or_else(|_| panic!("Set QDRANT_CLUSTER_PORT env variable"))
        .parse::<u16>()
        .expect("QDRANT_CLUSTER_PORT must be a valid u16");
    let api_key =
        env::var("QDRANT_API_KEY").unwrap_or_else(|_| panic!("Set QDRANT_API_KEY env variable"));

    Ok(Qdrant::from_url(&format!("{endpoint}:{port}"))
        .api_key(api_key)
        .build()?)
}

pub fn create_embedding_model() -> Result<TextEmbedding> {
    TextEmbedding::try_new(
        InitOptions::new(EmbeddingModel::AllMiniLML6V2).with_show_download_progress(true),
    )
    .map_err(|e| anyhow::anyhow!("Failed to create embedding model: {}", e))
}

pub async fn create_collection(client: &Qdrant, collection_name: &str) -> Result<()> {
    let mut sparse_vector_config = SparseVectorsConfigBuilder::default();
    sparse_vector_config.add_named_vector_params("name", SparseVectorParamsBuilder::default());

    client
        .create_collection(
            CreateCollectionBuilder::new(collection_name)
                .vectors_config(VectorsConfig {
                    config: Some(Config::Params(
                        VectorParamsBuilder::new(384, Distance::Cosine).build(),
                    )),
                })
                .sparse_vectors_config(sparse_vector_config)
                .build(),
        )
        .await?;

    Ok(())
}

pub async fn add_document(
    client: &Qdrant,
    collection_name: &str,
    model: &TextEmbedding,
    title: String,
    content: String,
    category: String,
) -> Result<Uuid> {
    let doc = Document::new(title, content, category);
    let text = format!("{}\n{}\n{}", doc.title, doc.content, doc.category);
    let embedding = model.embed(vec![text], None)?;

    let mut payload: HashMap<String, Value> = HashMap::new();
    payload.insert("id".into(), Value::String(doc.id.to_string()));
    payload.insert("title".into(), Value::String(doc.title.clone()));
    payload.insert("content".into(), Value::String(doc.content.clone()));
    payload.insert("category".into(), Value::String(doc.category.clone()));
    payload.insert("created_at".into(), Value::Number(doc.created_at.into()));
    payload.insert("updated_at".into(), Value::Number(doc.updated_at.into()));

    let point = PointStruct::new(doc.id.to_string(), embedding[0].clone(), payload);

    client
        .upsert_points(UpsertPointsBuilder::new(collection_name, vec![point]).build())
        .await?;

    Ok(doc.id)
}

pub async fn search_documents(
    client: &Qdrant,
    collection_name: &str,
    query_embedding: &[f32],
    limit: usize,
) -> Result<SearchResponse> {
    let results = client
        .search_points(
            SearchPointsBuilder::new(collection_name, query_embedding, limit as u64)
                .with_payload(true)
                .build(),
        )
        .await?;

    Ok(results)
}

pub async fn remove_document_by_id(
    client: &Qdrant,
    collection_name: &str,
    id: &str,
) -> Result<bool> {
    client
        .delete_points(
            DeletePointsBuilder::new(collection_name)
                .points(vec![PointId::from(id.to_string())])
                .build(),
        )
        .await?;

    Ok(true)
}