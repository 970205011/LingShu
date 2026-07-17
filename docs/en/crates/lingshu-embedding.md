# lingshu-embedding

## Overview

`lingshu-embedding` is the **vectorization service module**, providing text vectorization functionality for semantic search, knowledge base retrieval, and other scenarios.

## Core Features

### Vectorization Service

- `EmbeddingService` — Vectorization service main interface
- **Batch Vectorization** — Supports batch text vectorization
- **Semantic Similarity Calculation** — Calculates similarity between vectors

### Multi-Model Support

- OpenAI Embeddings
- Anthropic Claude Embeddings
- Other embedding services

### Primary/Backup Switching

- **Automatic Failover** — Switches to backup service when primary fails
- **Load Balancing** — Supports multi-service load balancing

## Usage Scenarios

- Knowledge Base Retrieval — Vectorize documents for semantic search
- Context Compression — Intelligent context management through vectorization
- Recommendation System — Content recommendation based on semantic similarity