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
        # Read the backup file and filter out the \restrict line
        with open(backup_file, 'r', encoding='utf-8') as f:
            lines = f.readlines()
        
        # Filter out the \restrict line
        filtered_content = ''.join([line for line in lines if not line.strip().startswith('\\restrict')])
        
        # Use psql with stdin to execute the SQL commands
        command = ["psql", db_url]
        
        result = subprocess.run(command, input=filtered_content, text=True, capture_output=True, check=True)
        print("✅ Restore successful.")
        
    except subprocess.CalledProcessError as e:
        print(f"❌ Error during restore: {e}")
        if e.stderr:
            print(f"Error details: {e.stderr}")
    except FileNotFoundError:
        print("❌ Error: 'psql' not found. Please add PostgreSQL bin directory to your PATH.")
    except Exception as e:
        print(f"❌ Error: {e}")

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: python restore_db.py <backup_file.sql>")
    else:
        restore_database(sys.argv[1])