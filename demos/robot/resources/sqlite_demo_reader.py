import sqlite3

DB_PATH = "/tmp/gateway-demo.db"

db = sqlite3.connect(DB_PATH)

print(f"Database: {DB_PATH}")
print("\nTables:")

for row in db.execute(
    "SELECT name FROM sqlite_master WHERE type='table'"
):
    print(f"  {row[0]}")

print("\nRecent measurements:")

for row in db.execute(
    "SELECT * FROM measurements ORDER BY rowid DESC LIMIT 8"
):
    print(row)

db.close()