use super::*;

#[derive(Serialize)]
pub(super) struct BridgeProgress {
    vector_ids: Vec<u8>,
    bridge_open: bool,
}

impl BridgeProgress {
    pub(super) fn load(
        conn: &Connection,
        user_id: i64,
    ) -> rusqlite::Result<Self> {
        let bridge_open: bool = conn.query_row(
            "SELECT bridge_open
             FROM player_saves
             WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )?;

        let mut stmt = conn.prepare(
            "SELECT item_id
             FROM player_vectors
             WHERE user_id = ?1
             ORDER BY item_id",
        )?;

        let vector_ids = stmt
            .query_map([user_id], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<u8>>>()?;

        Ok(Self {
            vector_ids,
            bridge_open,
        })
    }
}

#[derive(Deserialize)]
pub(super) struct PickupRequest {
    id: u8,
}

#[derive(Deserialize)]
pub(super) struct BridgeRequest {
    first: u8,
    second: u8,
    c1: f32,
    c2: f32,
}

// Menyimpan item vektor ke inventory pemain.
pub(super) async fn pickup(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PickupRequest>,
) -> Result<Json<BridgeProgress>, ApiError> {
    let user_id = session_user(&state, &headers)?;

    if !game_wasm::vector_item_exists(req.id) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Item vektor tidak valid.",
        ));
    }

    tokio::task::spawn_blocking(move || {
        let mut conn = lock(&state.db)?;

        let tx = conn
            .transaction_with_behavior(
                TransactionBehavior::Immediate
            )
            .map_err(internal_error)?;

        tx.execute(
            "INSERT INTO player_vectors (user_id, item_id)
             VALUES (?1, ?2)
             ON CONFLICT (user_id, item_id) DO NOTHING",
            params![user_id, req.id],
        )
        .map_err(internal_error)?;

        let progress = BridgeProgress::load(&tx, user_id)
            .map_err(internal_error)?;

        tx.commit().map_err(internal_error)?;

        Ok(progress)
    })
    .await
    .map_err(internal_error)?
    .map(Json)
}

// Memvalidasi kepemilikan vektor dan jawaban pemain.
pub(super) async fn solve(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<BridgeRequest>,
) -> Result<Json<BridgeProgress>, ApiError> {
    let user_id = session_user(&state, &headers)?;

    if !game_wasm::vector_bridge_check(
        req.first,
        req.second,
        req.c1,
        req.c2,
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Basis atau kombinasi linear tidak tepat.",
        ));
    }

    tokio::task::spawn_blocking(move || {
        let mut conn = lock(&state.db)?;

        let tx = conn
            .transaction_with_behavior(
                TransactionBehavior::Immediate
            )
            .map_err(internal_error)?;

        let owned: i64 = tx.query_row(
            "SELECT COUNT(*)
             FROM player_vectors
             WHERE user_id = ?1
             AND item_id IN (?2, ?3)",
            params![user_id, req.first, req.second],
            |row| row.get(0),
        )
        .map_err(internal_error)?;

        if owned != 2 {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "Kedua vektor harus dimiliki pemain.",
            ));
        }

        tx.execute(
            "UPDATE player_saves
             SET bridge_open = 1,
                 updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?1",
            [user_id],
        )
        .map_err(internal_error)?;

        let progress = BridgeProgress::load(&tx, user_id)
            .map_err(internal_error)?;

        tx.commit().map_err(internal_error)?;

        Ok(progress)
    })
    .await
    .map_err(internal_error)?
    .map(Json)
}