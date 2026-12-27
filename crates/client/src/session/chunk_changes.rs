use shared::grid::ChunkPos;

#[derive(Default, Debug)]
pub struct ClientChunkChanges {
    pub loaded_chunks: Vec<ChunkPos>,
    pub unloaded_chunks: Vec<ChunkPos>,
}
