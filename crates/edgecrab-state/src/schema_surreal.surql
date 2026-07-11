DEFINE TABLE session SCHEMAFULL;
DEFINE FIELD id ON session TYPE string;
DEFINE FIELD source ON session TYPE string;
DEFINE FIELD user_id ON session TYPE option<string>;
DEFINE FIELD model ON session TYPE option<string>;
DEFINE FIELD system_prompt ON session TYPE option<string>;
DEFINE FIELD parent_session_id ON session TYPE option<string>;
DEFINE FIELD started_at ON session TYPE float;
DEFINE FIELD ended_at ON session TYPE option<float>;
DEFINE FIELD end_reason ON session TYPE option<string>;
DEFINE FIELD message_count ON session TYPE int DEFAULT 0;
DEFINE FIELD tool_call_count ON session TYPE int DEFAULT 0;
DEFINE FIELD input_tokens ON session TYPE int DEFAULT 0;
DEFINE FIELD output_tokens ON session TYPE int DEFAULT 0;
DEFINE FIELD cache_read_tokens ON session TYPE int DEFAULT 0;
DEFINE FIELD cache_write_tokens ON session TYPE int DEFAULT 0;
DEFINE FIELD reasoning_tokens ON session TYPE int DEFAULT 0;
DEFINE FIELD estimated_cost_usd ON session TYPE option<float>;
DEFINE FIELD title ON session TYPE option<string>;
DEFINE FIELD handoff_state ON session TYPE option<string>;
DEFINE FIELD handoff_platform ON session TYPE option<string>;
DEFINE FIELD handoff_error ON session TYPE option<string>;

DEFINE TABLE message SCHEMAFULL;
DEFINE FIELD session ON message TYPE record<session>;
DEFINE FIELD role ON message TYPE string;
DEFINE FIELD content ON message TYPE string;
DEFINE FIELD reasoning ON message TYPE option<string>;
DEFINE FIELD tool_calls ON message TYPE option<any>;
DEFINE FIELD tool_call_id ON message TYPE option<string>;
DEFINE FIELD created_at ON message TYPE float;

DEFINE TABLE model_transfer SCHEMAFULL;
DEFINE FIELD session_id ON model_transfer TYPE string;
DEFINE FIELD from_model ON model_transfer TYPE string;
DEFINE FIELD to_model ON model_transfer TYPE string;
DEFINE FIELD brief ON model_transfer TYPE string;
DEFINE FIELD ts ON model_transfer TYPE float;

DEFINE TABLE goal SCHEMAFULL;
DEFINE FIELD session ON goal TYPE record<session>;
DEFINE FIELD goal_text ON goal TYPE string;
DEFINE FIELD subgoals ON goal TYPE array;
DEFINE FIELD status ON goal TYPE string DEFAULT "active";
DEFINE FIELD turns_used ON goal TYPE int DEFAULT 0;
DEFINE FIELD max_turns ON goal TYPE int DEFAULT 20;
DEFINE FIELD paused_reason ON goal TYPE option<string>;
DEFINE FIELD last_verdict ON goal TYPE option<string>;
DEFINE FIELD last_reason ON goal TYPE option<string>;
DEFINE FIELD consecutive_parse_failures ON goal TYPE int DEFAULT 0;

DEFINE TABLE schema_version SCHEMAFULL;
DEFINE FIELD version ON schema_version TYPE int;

INSERT INTO schema_version { version: 10 };