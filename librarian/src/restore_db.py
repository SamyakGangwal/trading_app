import os
import subprocess
import sys
from dotenv import load_dotenv

load_dotenv()

def restore_database(backup_file):
    db_url = os.getenv("DATABASE_URL")
    if not db_url:
        print("Error: DATABASE_URL not found in .env or environment variables.")
        return

    if not os.path.exists(backup_file):
        print(f"Error: Backup file '{backup_file}' not found.")
        return

    print(f"♻️  Restoring database from {backup_file}...")
    print("⚠️  Warning: This will overwrite existing data due to --clean flag in backup.")
    
    try:
        # Use psql to execute the SQL commands in the backup file
        command = ["psql", db_url, "-f", backup_file]
        
        subprocess.run(command, check=True)
        print("✅ Restore successful.")
        
    except subprocess.CalledProcessError as e:
        print(f"❌ Error during restore: {e}")
    except FileNotFoundError:
        print("❌ Error: 'psql' not found. Please add PostgreSQL bin directory to your PATH.")

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: python restore_db.py <backup_file.sql>")
    else:
        restore_database(sys.argv[1])