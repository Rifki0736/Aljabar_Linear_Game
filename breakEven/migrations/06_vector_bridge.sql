CREATE TABLE player_vectors (
    user_id INTEGER NOT NULL
        REFERENCES player_saves(user_id)
        ON DELETE CASCADE,

    item_id INTEGER NOT NULL
        CHECK (item_id BETWEEN 0 AND 3),

    PRIMARY KEY (user_id, item_id)
);

ALTER TABLE player_saves
ADD COLUMN bridge_open INTEGER NOT NULL DEFAULT 0
CHECK (bridge_open IN (0, 1));