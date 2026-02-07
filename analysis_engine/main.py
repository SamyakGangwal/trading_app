import time
import os
from db import fetch_unread_papers, save_analysis, get_hallucinations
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
        pdf_path = os.path.join(PDF_DIR, f"{paper['id']}.pdf")
        
        if not os.path.exists(pdf_path):
            print(f"⚠️ PDF not found: {pdf_path}")
            continue

        print(f"Reading: {paper['title']}...")
        
        # Step A: Extract Text
        raw_text = extract_text_from_pdf(pdf_path)
        
        if raw_text:
            # Step B: AI Analysis
            print("   -> Sending to Llama 3...")
            analysis = agent.analyze_paper(raw_text, constraints)
            
            if analysis:
                # Step C: Save Result
                save_analysis(paper['id'], analysis)
                print("   ✅ Analysis Saved.")
            else:
                print("   ❌ Analysis Failed.")
        
        # Sleep briefly to not overheat the CPU/GPU
        time.sleep(2)

if __name__ == "__main__":
    # In production, you might run this inside a while True loop with a long sleep
    run_analysis_cycle()