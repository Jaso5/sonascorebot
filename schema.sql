CREATE TABLE IF NOT EXISTS records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    -- The message_id of the reply with sticker
    reply_id INTEGER NOT NULL UNIQUE,
    -- The message_id of the target message
    message_id INTEGER NOT NULL,
    giver TEXT NOT NULL,
    recvr TEXT NOT NULL,
    channel TEXT NOT NULL,
    value INT NOT NULL,
    species STRING NOT NULL,
    date INT NOT NULL
)
