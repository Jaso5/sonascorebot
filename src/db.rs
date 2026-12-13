use jiff::Timestamp;
use rusqlite::Connection;

// pub struct Record {
//     /// Telegram message ID
//     pub reply_id: i64,
//     pub message_id: i64,
//     pub giver: String,
//     pub recvr: String,
//     pub channel: String,
//     pub value: i32,
//     pub species: String,
//     pub date: Timestamp,
// }

pub struct DbClient {
    conn: Connection,
}

impl DbClient {
    pub fn new() -> Self {
        let conn = Connection::open("./points.db").expect("Could not open database on ./points.db");
        Self { conn }
    }

    pub fn add_record(
        &mut self,
        reply_id: i64,
        message_id: i64,
        giver: &str,
        recvr: &str,
        channel: &str,
        channel_id: i64,
        value: i32,
        species: &str,
        timestamp: Timestamp,
    ) {
        self.conn.execute(
            "INSERT INTO records (reply_id, message_id, giver, recvr, channel, channel_id, value, species, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            (reply_id, message_id,  giver, recvr, channel, channel_id, value, species, timestamp.as_second()),
        ).unwrap();
    }

    pub fn get_total(&mut self, recvr: &str, species: &str) -> Option<i32> {
        self.conn
            .query_one(
                "SELECT Sum(value) FROM records WHERE recvr = ?1 and species = ?2",
                (recvr, species),
                |row| row.get::<_, i32>(0),
            )
            .ok()
    }
}
