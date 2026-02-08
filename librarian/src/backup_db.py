import os
import subprocess
from datetime import datetime
from dotenv import load_dotenv

# Load environment variables to get DATABASE_URL
load_dotenv()

def dump_database():
    db_url = os.getenv("DATABASE_URL")
    if not db_url:
        print("Error: DATABASE_URL not found in .env or environment variables.")
        return

    # Generate a filename with a timestamp
    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    filename = f"backup_{timestamp}.sql"
    
    print(f"📦 Dumping database to {filename}...")
    
    try:
        # Construct the pg_dump command
        # --clean: Include commands to DROP databases/tables before creating them
        # --if-exists: Use IF EXISTS when dropping
        # --no-owner: Skip ownership commands (improves portability)
        command = ["pg_dump", db_url, "--clean", "--if-exists", "--no-owner", "-f", filename]
        
        subprocess.run(command, check=True)
        print(f"✅ Backup successful: {filename}")
        
    except subprocess.CalledProcessError as e:
        print(f"❌ Error during backup: {e}")
    except FileNotFoundError:
        print("❌ Error: 'pg_dump' not found. Please add PostgreSQL bin directory to your PATH.")

if __name__ == "__main__":
    dump_database()