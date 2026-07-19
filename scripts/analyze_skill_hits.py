import sqlite3
import os
import json
from collections import defaultdict, Counter
from pathlib import Path

DB_PATH = ".trae/state.db"
SKILLS_DIR = os.path.expanduser("~/.lingshu/skills")

def load_user_messages(db_path):
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()
    cursor.execute("""
        SELECT session_id, content, timestamp 
        FROM messages 
        WHERE role = 'user' AND active = 1 AND content IS NOT NULL AND content != ''
        ORDER BY timestamp ASC
    """)
    messages = []
    for row in cursor.fetchall():
        session_id, content, timestamp = row
        messages.append({
            "session_id": session_id,
            "content": content.strip(),
            "timestamp": timestamp
        })
    conn.close()
    return messages

def load_skills(skills_dir):
    skills = []
    skills_path = Path(skills_dir)
    if not skills_path.exists():
        return skills
    
    for root, dirs, files in os.walk(skills_path):
        dirs[:] = [d for d in dirs if not d.startswith('.')]
        
        if "SKILL.md" in files:
            skill_md = Path(root) / "SKILL.md"
            try:
                content = skill_md.read_text()
                rel_path = Path(root).relative_to(skills_path)
                name = str(rel_path).replace(os.sep, '-')
                
                description = ""
                triggers = []
                intents = []
                file_patterns = []
                
                lines = content.split('\n')
                in_frontmatter = False
                frontmatter_lines = []
                
                for line in lines:
                    if line.startswith('---'):
                        if in_frontmatter:
                            break
                        in_frontmatter = True
                        continue
                    if in_frontmatter:
                        frontmatter_lines.append(line)
                        continue
                
                for fl in frontmatter_lines:
                    if fl.startswith('description:'):
                        description = fl.split(':', 1)[1].strip().strip('"').strip("'")
                    elif fl.startswith('triggers:'):
                        parts = fl.split(':', 1)[1].strip()
                        if parts.startswith('['):
                            try:
                                triggers = json.loads(parts)
                            except:
                                triggers = [t.strip() for t in parts.strip('[]').split(',') if t.strip()]
                    elif fl.startswith('intents:'):
                        parts = fl.split(':', 1)[1].strip()
                        if parts.startswith('['):
                            try:
                                intents = json.loads(parts)
                            except:
                                intents = [t.strip() for t in parts.strip('[]').split(',') if t.strip()]
                    elif fl.startswith('file_patterns:'):
                        parts = fl.split(':', 1)[1].strip()
                        if parts.startswith('['):
                            try:
                                file_patterns = json.loads(parts)
                            except:
                                file_patterns = [t.strip() for t in parts.strip('[]').split(',') if t.strip()]
                
                if not description:
                    description_start = content.find('# ')
                    if description_start != -1:
                        end_idx = content.find('\n', description_start)
                        if end_idx != -1:
                            description = content[description_start+2:end_idx].strip()
                
                skills.append({
                    "name": name,
                    "description": description,
                    "triggers": triggers,
                    "intents": intents,
                    "file_patterns": file_patterns,
                    "path": str(rel_path),
                    "content_preview": content[:200]
                })
            except Exception as e:
                print(f"Error loading skill {root}: {e}")
    
    return skills

def match_skill(message, skill):
    content = message.lower()
    
    match_score = 0
    match_reasons = []
    
    if skill["triggers"]:
        for trigger in skill["triggers"]:
            if trigger.lower() in content:
                match_score += 3
                match_reasons.append(f"trigger: {trigger}")
    
    if skill["intents"]:
        for intent in skill["intents"]:
            if intent.lower() in content:
                match_score += 2
                match_reasons.append(f"intent: {intent}")
    
    if skill["description"]:
        desc_tokens = [t.lower() for t in skill["description"].split() if len(t) > 2]
        content_tokens = content.split()
        matched_desc = sum(1 for t in desc_tokens if t in content_tokens)
        if matched_desc >= 2:
            match_score += matched_desc
            match_reasons.append(f"description match ({matched_desc} tokens)")
    
    if skill["name"].lower() in content:
        match_score += 5
        match_reasons.append(f"skill name mentioned: {skill['name']}")
    
    return match_score, match_reasons

def calculate_hit_rates(messages, skills):
    stats = {
        "total_messages": len(messages),
        "matched_messages": 0,
        "no_match_messages": 0,
        "per_skill_matches": defaultdict(int),
        "match_distribution": Counter(),
        "matched_details": []
    }
    
    for msg in messages:
        best_skill = None
        best_score = 0
        best_reasons = []
        
        for skill in skills:
            score, reasons = match_skill(msg["content"], skill)
            if score > best_score:
                best_score = score
                best_skill = skill
                best_reasons = reasons
        
        if best_score > 0:
            stats["matched_messages"] += 1
            stats["per_skill_matches"][best_skill["name"]] += 1
            stats["match_distribution"][best_score] += 1
            stats["matched_details"].append({
                "content": msg["content"],
                "skill": best_skill["name"],
                "score": best_score,
                "reasons": best_reasons,
                "session_id": msg["session_id"]
            })
        else:
            stats["no_match_messages"] += 1
    
    stats["hit_rate"] = stats["matched_messages"] / stats["total_messages"] if stats["total_messages"] > 0 else 0
    
    return stats

def generate_golden_replays(messages, skills, top_n=50):
    replays = []
    
    for msg in messages[:top_n]:
        best_skill = None
        best_score = 0
        
        for skill in skills:
            score, _ = match_skill(msg["content"], skill)
            if score > best_score:
                best_score = score
                best_skill = skill
        
        if best_score >= 5:
            mode = f'Skill {{ slug: "{best_skill["name"]}" }}'
            reason = f"skill_match_{best_skill['name']}"
        else:
            mode = "React"
            reason = "default_react"
        
        replays.append({
            "name": f"msg_{msg['timestamp']:.0f}",
            "input": msg["content"],
            "expected_mode": mode,
            "expected_toolsets": [],
            "expected_route_reason": reason
        })
    
    return replays

def main():
    print("=" * 70)
    print("Lingshu Skill Hit Rate Analysis")
    print("=" * 70)
    
    print("\n[1/3] Loading user messages from database...")
    messages = load_user_messages(DB_PATH)
    print(f"  Found {len(messages)} user messages")
    
    print("\n[2/3] Loading available skills (recursive)...")
    skills = load_skills(SKILLS_DIR)
    print(f"  Found {len(skills)} skills")
    
    if skills:
        print("\n  Skills loaded (sample):")
        for skill in skills[:10]:
            desc = skill['description'][:50] + "..." if skill['description'] else ""
            print(f"    - {skill['name']}: {desc}")
        if len(skills) > 10:
            print(f"    ... and {len(skills) - 10} more")
    
    print("\n[3/3] Calculating hit rates...")
    stats = calculate_hit_rates(messages, skills)
    
    print("\n" + "=" * 70)
    print("Hit Rate Report")
    print("=" * 70)
    print(f"Total messages: {stats['total_messages']}")
    print(f"Matched messages: {stats['matched_messages']}")
    print(f"No match: {stats['no_match_messages']}")
    print(f"Overall hit rate: {stats['hit_rate'] * 100:.2f}%")
    
    print("\nTop 20 per-skill hit counts:")
    for skill_name, count in sorted(stats["per_skill_matches"].items(), key=lambda x: -x[1])[:20]:
        rate = count / stats["total_messages"] * 100
        print(f"  {skill_name}: {count} ({rate:.2f}%)")
    
    print("\nScore distribution:")
    for score, count in sorted(stats["match_distribution"].items()):
        print(f"  Score {score}: {count} messages")
    
    print("\nRecommended action:")
    hit_rate = stats["hit_rate"]
    if hit_rate < 0.15:
        print("  ⚠️  Hit rate < 15%: Phase 2 downgraded - only add manifest fields")
    elif hit_rate < 0.40:
        print("  ⚠️  Hit rate 15%-40%: Build deterministic rule-based router only")
    else:
        print("  ✅ Hit rate > 40%: Proceed with full plan")
    
    print("\n" + "=" * 70)
    print("Sample matched messages:")
    print("=" * 70)
    for detail in stats["matched_details"][:10]:
        print(f"\nMessage: {detail['content'][:100]}...")
        print(f"  Matched skill: {detail['skill']}")
        print(f"  Score: {detail['score']}")
        print(f"  Reasons: {', '.join(detail['reasons'])}")
    
    golden_replays = generate_golden_replays(messages, skills)
    print(f"\nGenerated {len(golden_replays)} golden replay entries")
    
    output_dir = "specs/lingshu/006-core编排优化方案/data"
    os.makedirs(output_dir, exist_ok=True)
    
    with open(f"{output_dir}/hit_rate_report.json", "w") as f:
        json.dump(stats, f, indent=2, ensure_ascii=False)
    
    with open(f"{output_dir}/golden_replays.json", "w") as f:
        json.dump(golden_replays, f, indent=2, ensure_ascii=False)
    
    with open(f"{output_dir}/skills.json", "w") as f:
        json.dump(skills, f, indent=2, ensure_ascii=False)
    
    print(f"\nReports saved to {output_dir}/")

if __name__ == "__main__":
    main()
