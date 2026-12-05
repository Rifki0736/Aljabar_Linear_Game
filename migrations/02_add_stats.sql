-- Statistik: berapa kali player terdeteksi trainer.
ALTER TABLE player_saves
    ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;