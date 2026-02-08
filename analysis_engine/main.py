import time
import os
from db import fetch_unread_papers, save_analysis, get_hallucinations, mark_analysis_failed
from pdf_processor import extract_text_from_pdf
from llm_agent import ResearchAgent

# Configuration
PDF_DIR = "../librarian/data/pdfs"  # Point to where Rust saved them

def run_analysis_cycle():
    print("🧠 Analysis Engine Starting...")
    
    # 1. Initialize Agent
    agent = ResearchAgent()
    
    # 2. Get "Punishment" Rules
    constraints = get_hallucinations()
    
    # 3. Find Papers
    papers = fetch_unread_papers()
    if not papers:
        print("💤 No new papers to process.")
        return

    print(f"📄 Found {len(papers)} unread papers.")

    for paper in papers:
        # Sanitize paper ID for filename (same as librarian does)
        # "cond-mat/0001434" -> "cond-mat_0001434.pdf"
        safe_filename = paper['id'].replace("/", "_")
        pdf_path = os.path.join(PDF_DIR, f"{safe_filename}.pdf")
        
        if not os.path.exists(pdf_path):
            print(f"⚠️ PDF not found: {pdf_path}")
            continue

        print(f"Reading: {paper['title']}...")
        
        # Step A: Extract Text
        raw_text = extract_text_from_pdf(pdf_path)
        
        if raw_text:
            # Step B: AI Analysis (with retry on failure)
            print("   -> Sending to Llama 3...")
            analysis, error = agent.analyze_paper(raw_text, constraints)
            
            # Retry once if failed
            if not analysis:
                print("   🔄 Retrying...")
                first_error = error  # Keep track of first error
                time.sleep(1)
                analysis, error = agent.analyze_paper(raw_text, constraints)
                # If second attempt also failed, combine error messages
                if not analysis and first_error:
                    error = f"1st attempt: {first_error} | 2nd attempt: {error}"
            
            if analysis:
                # Step C: Save Result
                save_analysis(paper['id'], analysis)
                print("   ✅ Analysis Saved.")
            else:
                # Log the failure with details
                print(f"   ❌ Analysis Failed after retry.")
                print(f"   📋 Paper ID: {paper['id']}")
                print(f"   🔍 Error: {error if error else 'Unknown error - no error message returned'}")
                mark_analysis_failed(paper['id'], error if error else "Unknown error")
        else:
            # PDF extraction failed
            print(f"   ❌ PDF extraction failed for paper {paper['id']}")
            mark_analysis_failed(paper['id'], "PDF text extraction failed")
        
        # Sleep briefly to not overheat the CPU/GPU
        time.sleep(2)

if __name__ == "__main__":
    # In production, you might run this inside a while True loop with a long sleep
    run_analysis_cycle()