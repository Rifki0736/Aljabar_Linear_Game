ALTER TABLE player_saves
ADD COLUMN is_winning INTEGER NOT NULL DEFAULT 0
CHECK (is_winning IN (0, 1));