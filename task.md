# **Assignment 1 Write-up**

# Project: Autonomous Ecosystems — Evolution Under Constraints

## Goal

Build a predator–prey ecosystem where complex behavior emerges from local sensing, weighted steering, and heritable DNA. You must optimize the engine to handle high population counts via spatial partitioning.

---

## Part 1: Autonomous Behavior (Primary)

### 1.1 Required Agents

- **Food:** Static entities providing energy.
- **Herbivores:** Seek food, flee predators.
- **Predators:** Hunt herbivores, ignore static food.

### 1.2 Steering & Arbitration

- **Behaviors:** Implement **Wander**, **Seek**, **Flee**, and **Arrival** (slowing down when approaching a target). All must be vector-based.
- **Arbitration:** You must choose and justify one method:
    - **Weighted Blend:** Forces are summed (Ftotal=w1s+w2f...).
    - **Priority Switching:** A state machine (e.g., if "Fear" > 0.8, ignore "Hunger").

### 1.3 The Local Sensing Rule (Non-Negotiable)

Agents are prohibited from scanning global arrays (e.g., `allHerbivores.length`). They must query a **Spatial Partitioning** structure to "see" only what is within their `perception` radius.

---

## Part 2: The Evolutionary System

### 2.1 DNA & Derived Physics

Each agent is initialized with a DNA object. The physical body is derived from these genes:

- **Size (s):** 0.6 – 1.6
- **MaxSpeed:** 1.0 – 4.5
- **Agility:** 0.6 – 1.6
- **Perception:** 30 – 140
- **Genes for Weights:** `foodWeight`, `fearWeight`, `huntWeight`.

**Physics Constraints:**

- **Mass:** m=s3
- **MaxForce (Turning Ability):** f=mbaseForce×Agility
    - *Note: You must clamp m≥0.3 to prevent infinite force in tiny agents.*

### 2.2 Energy & Metabolism

- **Emax:** 80×m
- **Frame Drain:** Edrain=(0.0025×m×speed2)+(0.0008×perception)+0.02
- **Eating:**
    - **Herbivore:** Within 6×s of food: E+25.
    - **Predator:** Within 7×s of herbivore: E+(50+20×prey.mass).
    - **Predation Rule:** Predators can only kill prey if Predator.size ≥ Prey.size×0.85.

### 2.3 Reproduction & Mutation

- **Conditions:** E>0.7×Emax AND a 5-second "cooldown" since the last birth.
- **Chance:** ≈8% per second.
- **Cost:** Parent pays 35% of Emax; Child starts with that amount.
- **Mutation:** 10% chance per gene for a ±10% shift, clamped to valid ranges.

---

## Part 3: Performance Engineering

### 3.1 Target & Benchmark

Maintain **~60 FPS** with **800+ total entities**.

- **Benchmark:** Show a real-time FPS counter. Measure average FPS over 60 seconds after a 30-second warm-up.

### 3.2 Spatial Partitioning

Implement either a **Uniform Grid** or a **Quadtree**.

- The structure must be rebuilt every frame.
- All neighbor sensing (eating, fleeing, seeking) **must** use the `query` method of your partition.

### 3.3 Comparison Mode

Include a toggle key (e.g., 'M') to switch between:

1. **Optimized Mode:** Using your spatial partition.
2. **Naive Mode:** Using nested loops (O(n2)).

---

## Part 4: Visualization & Debugging

- **Visual Toggles:** Perception radii, behavior states (color-coded), and the partition structure (grid lines or quadtree bounds).
- **Live Dashboard:** Display entity counts, average DNA values, and current Benchmark FPS.

---

## Part 5: Extension

Extend this simulation beyond the specifications above. Be creative.

---

## Part 5: Technical Report (1–2 Pages)

1. **Emergence:** Identify one behavior that emerged that you did not explicitly code.
2. **Evolutionary Trends:** Provide a chart of **Average Size** and **Average Speed** over 10 minutes. Did the population trend toward "Small and Fast" or "Large and Defensive"?