import psycopg2
from psycopg2.extras import RealDictCursor
import os
from dotenv import load_dotenv

load_dotenv()

def get_db_connection():
    return psycopg2.connect(os.getenv("DATABASE_URL"))

def fetch_unread_papers():
    conn = get_db_connection()
    cur = conn.cursor(cursor_factory=RealDictCursor)
    # Get papers that are downloaded but NOT processed
    cur.execute("""
        SELECT * FROM papers 
        WHERE downloaded = TRUE AND processed_by_ai = FALSE
        LIMIT 5
    """)
    papers = cur.fetchall()
    conn.close()
    return papers

def get_hallucinations():
    conn = get_db_connection()
    cur = conn.cursor(cursor_factory=RealDictCursor)
    cur.execute("SELECT hallucination_text, correction_text FROM ai_hallucinations")
    data = cur.fetchall()
    conn.close()
    return data

def save_analysis(paper_id, analysis_json):
    conn = get_db_connection()
    cur = conn.cursor()
    
    # Update the paper record with the summary/analysis
    # Note: We are storing the raw JSON in the 'summary' field for now, 
    # or you could add a new JSONB column 'ai_analysis' to your table (Recommended).
    cur.execute("""
        UPDATE papers 
        SET processed_by_ai = TRUE, 
            summary = %s 
        WHERE id = %s
    """, (str(analysis_json), paper_id))
    
    conn.commit()
    conn.close()

def mark_analysis_failed(paper_id, error_message):
    """Mark a paper as failed during AI processing."""
    conn = get_db_connection()
    cur = conn.cursor()
    
    # Keep processed_by_ai = FALSE so it can be retried later
    # Optionally log the error in the summary field
    cur.execute("""
        UPDATE papers 
        SET processed_by_ai = FALSE,
            summary = %s
        WHERE id = %s
    """, (f"AI_PROCESSING_FAILED: {error_message}", paper_id))
    
    conn.commit()
    conn.close()