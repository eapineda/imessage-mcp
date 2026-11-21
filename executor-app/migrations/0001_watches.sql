CREATE TABLE watches (
  chat_id INTEGER NOT NULL,
  t3_thread TEXT NOT NULL,
  webhook_url TEXT NOT NULL,
  last_seen_rowid INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  wakes INTEGER NOT NULL DEFAULT 0,
  last_polled_at INTEGER,
  last_ok_at INTEGER,
  last_error TEXT,
  error_count INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (chat_id, t3_thread)
);
