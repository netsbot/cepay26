# Ecosystem Simulation: Analysis and Findings

## 1. Emergent Behavior: Lotka-Volterra Population Oscillations
While reproduction and predation were explicitly coded, a striking **predatory "Boom and Bust" cycle** emerged. 

In the initial 10 seconds, the high predator population decimated the herbivores. This led to **Predator Starvation Waves**: as the herbivore population crashed, the predators began to starve en masse, dropping from 100 to ~30 within 30 seconds. The ecosystem then entered a "rebound phase" where the surviving herbivores had more space and food, leading to a stabilized, lower-density equilibrium.

---

## 2. Evolutionary Trends (10-Minute Analysis)
The herbivores show a distinct evolutionary trajectory toward **Resource Efficiency**.

| Trait | Initial Mean | 10-Min Trend | Survival Rationale |
| :--- | :--- | :--- | :--- |
| **Average Size** | 1.07 | **Increasing (1.23+)** | Larger size increases energy capacity and provides a natural defense against smaller predators. |
| **Average Speed** | 0.92 | **Decreasing (0.35)** | Energy drain is quadratic with speed. Slow-moving boids survive "energy droughts" better. |

**Final Population Profile:** The population settled on a **"Large and Efficient"** strategy. In a closed environment, speed is a luxury that leads to starvation, whereas size provides longevity.

---

## 3. Performance Analysis: Naive vs. Optimized
Comparison conducted with a total of **800 entities**.

| Mode | Performance | Technical Reflection |
| :--- | :--- | :--- |
| **Naive (O(N²))** | ~110-140 FPS | Highly jittery. Each frame requires $N^2$ distance checks (640,000 for 800 entities). |
| **Optimized (Quadtree)** | **160-500+ FPS** | Smooth and scalable. Sub-divides space so entities only check their immediate neighbors. |

### Reflection on Optimization
The transition from Naive to Quadtree-based spatial partitioning is the difference between a tech demo and a scalable simulation. The Quadtree reduces the complexity from quadratic to $O(N \log N)$, allowing the simulation to handle thousands of entities (offspring blooms) without impacting the user experience. This stability is critical for long-term evolutionary observation where population density can fluctuate wildly.
