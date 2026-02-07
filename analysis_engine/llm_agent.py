import ollama
import json

class ResearchAgent:
    def __init__(self, model="llama3"):
        self.model = model

    def analyze_paper(self, text, hallucination_constraints=[]):
        """
        Sends paper text to LLM and asks for structured JSON output.
        """
        
        # 1. Build the "Punishment" Context
        # If the AI messed up before, we remind it here.
        constraints_str = ""
        if hallucination_constraints:
            constraints_str = "CRITICAL INSTRUCTIONS (PREVIOUS FAILURES):\n"
            for h in hallucination_constraints:
                constraints_str += f"- DO NOT claim: {h['hallucination_text']}. {h['correction_text']}\n"

        # 2. Construct the Prompt
        system_prompt = f"""
        You are a Quantitative Researcher for a Hedge Fund. 
        Your job is to read academic papers and extract "Alpha Signals" for long-term investment.
        
        {constraints_str}

        Output strictly valid JSON with this structure:
        {{
            "summary": "2 sentence summary of the hypothesis.",
            "asset_class": "Stocks, Bonds, Crypto, or Macro?",
            "sentiment": "Bullish, Bearish, or Neutral?",
            "trading_signal": "Describe the specific strategy (e.g., 'Long low-volatility stocks').",
            "confidence_score": 0.0 to 1.0 (float),
            "relevance_to_retail": "High or Low? (Can a retail trader execute this?)"
        }}
        """

        # 3. Call Ollama
        try:
            response = ollama.chat(model=self.model, messages=[
                {'role': 'system', 'content': system_prompt},
                {'role': 'user', 'content': f"Analyze this text:\n\n{text[:15000]}"} # Limit context
            ])
            
            # 4. Clean and Parse JSON
            content = response['message']['content']
            # Find the JSON object in the response (sometimes models chat around it)
            start = content.find('{')
            end = content.rfind('}') + 1
            json_str = content[start:end]
            
            return json.loads(json_str)
            
        except Exception as e:
            print(f"⚠️ LLM Error: {e}")
            return None