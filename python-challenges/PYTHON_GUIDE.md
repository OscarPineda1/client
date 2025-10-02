# 🐍 Python Data Science - Guía Completa

Python domina el ecosistema de ciencia de datos, inteligencia artificial y automatización. Esta guía te convertirá en un científico de datos completo.

## 🎯 ¿Por qué Python es el rey de Data Science?

- **Ecosistema maduro**: NumPy, Pandas, Scikit-learn, PyTorch
- **Versatilidad**: Web, automation, ML, análisis, visualización
- **Adopción masiva**: Google, Netflix, Instagram, Spotify
- **Demanda laboral**: Data Scientists $90k-150k+ USD
- **Facilidad de aprendizaje** con poder enterprise

## 📚 Roadmap de Aprendizaje

### Nivel 1: Data Fundamentals (Semana 1-2)

#### Core Libraries

- [ ] **NumPy**: Arrays y computación numérica
- [ ] **Pandas**: Manipulación de datos
- [ ] **Matplotlib/Seaborn**: Visualización
- [ ] **Jupyter**: Notebooks interactivos
- [ ] **Requests**: APIs y web scraping

#### Ejercicios Básicos

```bash
# Análisis exploratorio de datos
python src/data_science/exploratory_analysis.py

# Visualizaciones avanzadas
python src/visualization/advanced_plots.py

# Web scraping
python src/web_scraping/scraper_demo.py
```

### Nivel 2: Machine Learning (Semana 3-4)

#### Algoritmos desde Cero

- [ ] **Linear Regression**
- [ ] **Logistic Regression**
- [ ] **Decision Trees**
- [ ] **K-Means Clustering**
- [ ] **Neural Networks**

#### Scikit-learn Mastery

- [ ] **Model Selection**
- [ ] **Cross Validation**
- [ ] **Pipeline Creation**
- [ ] **Feature Engineering**
- [ ] **Hyperparameter Tuning**

### Nivel 3: Deep Learning (Semana 5-6)

#### PyTorch/TensorFlow

- [ ] **Neural Network Architecture**
- [ ] **Computer Vision (CNN)**
- [ ] **Natural Language Processing (RNN/Transformers)**
- [ ] **Generative Models (GAN)**
- [ ] **Transfer Learning**

#### Proyectos Avanzados

- [ ] Clasificador de imágenes
- [ ] Chatbot con NLP
- [ ] Sistema de recomendaciones
- [ ] Análisis de sentimientos

### Nivel 4: MLOps & Production (Semana 7-8)

#### Deployment

- [ ] **FastAPI**: APIs de ML
- [ ] **Docker**: Containerización
- [ ] **MLflow**: Experiment tracking
- [ ] **Streamlit**: Apps interactivas
- [ ] **Apache Airflow**: Workflows

#### Optimización

- [ ] **Model Optimization**
- [ ] **Distributed Computing**
- [ ] **Model Monitoring**
- [ ] **A/B Testing**

## 🔧 Estructura del Proyecto

```
python-challenges/
├── pyproject.toml              # Poetry configuration
├── requirements.txt            # Pip dependencies
├── src/
│   ├── data_science/          # Data analysis & EDA
│   ├── machine_learning/      # ML algorithms from scratch
│   ├── deep_learning/         # Neural networks & DL
│   ├── nlp/                   # Natural Language Processing
│   ├── computer_vision/       # Image processing & CV
│   ├── web_scraping/          # Data collection
│   ├── visualization/         # Advanced plotting
│   ├── automation/            # Process automation
│   └── utils/                 # Utility functions
├── notebooks/                 # Jupyter notebooks
├── data/                      # Sample datasets
├── models/                    # Trained models
└── tests/                     # Unit tests
```

## 🚀 Comandos Esenciales

### Environment Setup

```bash
# Con Poetry (recomendado)
poetry install
poetry shell
poetry add numpy pandas matplotlib

# Con pip
pip install -r requirements.txt
python -m venv venv
venv\Scripts\activate  # Windows
source venv/bin/activate  # Linux/Mac
```

### Development Workflow

```bash
# Jupyter Lab
jupyter lab

# Ejecutar scripts
python src/data_science/advanced_analyzer.py

# Testing
pytest tests/

# Linting y formato
black src/
flake8 src/
mypy src/
```

### ML Pipeline

```bash
# Entrenar modelo
python src/machine_learning/train_model.py

# Evaluar modelo
python src/machine_learning/evaluate_model.py

# Deploy API
uvicorn src.api.main:app --reload
```

## 📊 Laboratorios Prácticos

### Lab 1: Data Analysis Mastery

```python
# Análisis exploratorio avanzado
import pandas as pd
import numpy as np
import matplotlib.pyplot as plt
import seaborn as sns

class AdvancedEDA:
    def __init__(self, data: pd.DataFrame):
        self.data = data
        self.numeric_cols = data.select_dtypes(include=[np.number]).columns
        self.categorical_cols = data.select_dtypes(include=['object']).columns

    def missing_data_analysis(self):
        """Análisis profundo de datos faltantes"""
        missing = self.data.isnull().sum()
        missing_percent = 100 * missing / len(self.data)

        missing_table = pd.DataFrame({
            'Missing Count': missing,
            'Percentage': missing_percent
        })

        return missing_table[missing_table['Missing Count'] > 0].sort_values(
            'Percentage', ascending=False
        )

    def correlation_analysis(self):
        """Matriz de correlación con clustering"""
        corr_matrix = self.data[self.numeric_cols].corr()

        plt.figure(figsize=(12, 8))
        sns.clustermap(corr_matrix, annot=True, cmap='coolwarm', center=0)
        plt.title('Correlation Matrix with Hierarchical Clustering')
        plt.show()

        return corr_matrix
```

### Lab 2: Machine Learning from Scratch

```python
# Implementación de Linear Regression desde cero
import numpy as np
from typing import Tuple

class LinearRegressionFromScratch:
    def __init__(self, learning_rate: float = 0.01, max_iterations: int = 1000):
        self.learning_rate = learning_rate
        self.max_iterations = max_iterations
        self.weights = None
        self.bias = None
        self.cost_history = []

    def fit(self, X: np.ndarray, y: np.ndarray) -> None:
        """Entrenar el modelo usando gradient descent"""
        n_samples, n_features = X.shape

        # Inicializar parámetros
        self.weights = np.zeros(n_features)
        self.bias = 0

        # Gradient descent
        for i in range(self.max_iterations):
            # Forward pass
            y_pred = self.predict(X)

            # Calcular cost
            cost = self._mean_squared_error(y, y_pred)
            self.cost_history.append(cost)

            # Calcular gradients
            dw = (1/n_samples) * np.dot(X.T, (y_pred - y))
            db = (1/n_samples) * np.sum(y_pred - y)

            # Update parameters
            self.weights -= self.learning_rate * dw
            self.bias -= self.learning_rate * db

    def predict(self, X: np.ndarray) -> np.ndarray:
        """Hacer predicciones"""
        return np.dot(X, self.weights) + self.bias

    def _mean_squared_error(self, y_true: np.ndarray, y_pred: np.ndarray) -> float:
        """Calcular MSE"""
        return np.mean((y_true - y_pred) ** 2)
```

### Lab 3: Deep Learning con PyTorch

```python
# Red neuronal para clasificación de imágenes
import torch
import torch.nn as nn
import torch.optim as optim
from torch.utils.data import DataLoader
import torchvision.transforms as transforms

class ConvolutionalNeuralNetwork(nn.Module):
    def __init__(self, num_classes: int = 10):
        super(ConvolutionalNeuralNetwork, self).__init__()

        # Convolutional layers
        self.conv_layers = nn.Sequential(
            nn.Conv2d(3, 32, kernel_size=3, padding=1),
            nn.ReLU(),
            nn.MaxPool2d(2),

            nn.Conv2d(32, 64, kernel_size=3, padding=1),
            nn.ReLU(),
            nn.MaxPool2d(2),

            nn.Conv2d(64, 128, kernel_size=3, padding=1),
            nn.ReLU(),
            nn.MaxPool2d(2),
        )

        # Fully connected layers
        self.fc_layers = nn.Sequential(
            nn.Dropout(0.5),
            nn.Linear(128 * 4 * 4, 512),
            nn.ReLU(),
            nn.Dropout(0.5),
            nn.Linear(512, num_classes)
        )

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        x = self.conv_layers(x)
        x = x.view(x.size(0), -1)  # Flatten
        x = self.fc_layers(x)
        return x

class ModelTrainer:
    def __init__(self, model: nn.Module, device: torch.device):
        self.model = model.to(device)
        self.device = device
        self.criterion = nn.CrossEntropyLoss()
        self.optimizer = optim.Adam(model.parameters())

    def train_epoch(self, dataloader: DataLoader) -> float:
        self.model.train()
        total_loss = 0.0

        for batch_idx, (data, target) in enumerate(dataloader):
            data, target = data.to(self.device), target.to(self.device)

            self.optimizer.zero_grad()
            output = self.model(data)
            loss = self.criterion(output, target)
            loss.backward()
            self.optimizer.step()

            total_loss += loss.item()

        return total_loss / len(dataloader)
```

## 📈 Proyectos por Complejidad

### 🟢 Principiante

#### Análisis de Ventas

- [ ] **EDA completo** de dataset
- [ ] **Visualizaciones** interactivas
- [ ] **Insights** estadísticos
- [ ] **Dashboard** en Streamlit

#### Predictor de Precios

- [ ] **Linear regression** desde cero
- [ ] **Feature engineering**
- [ ] **Model validation**
- [ ] **API deployment**

### 🟡 Intermedio

#### Sistema de Recomendaciones

- [ ] **Collaborative filtering**
- [ ] **Content-based filtering**
- [ ] **Hybrid approach**
- [ ] **Real-time recommendations**

#### Análisis de Sentimientos

- [ ] **Text preprocessing**
- [ ] **Feature extraction** (TF-IDF, Word2Vec)
- [ ] **Model comparison**
- [ ] **Web interface**

### 🔴 Avanzado

#### Computer Vision Pipeline

- [ ] **Image classification** (CNN)
- [ ] **Object detection** (YOLO)
- [ ] **Image generation** (GAN)
- [ ] **Transfer learning**

#### NLP Transformer Model

- [ ] **Custom transformer** implementation
- [ ] **BERT fine-tuning**
- [ ] **Question answering system**
- [ ] **Multi-language support**

### ⚫ Expert Level

#### AutoML Platform

- [ ] **Automated feature engineering**
- [ ] **Neural architecture search**
- [ ] **Hyperparameter optimization**
- [ ] **Model deployment automation**
- [ ] **MLOps pipeline completo**

## 🛠️ Stack Tecnológico

### Data Science Core

- **NumPy** - Numerical computing
- **Pandas** - Data manipulation
- **Matplotlib/Seaborn** - Visualization
- **Plotly** - Interactive plots
- **Jupyter** - Interactive development

### Machine Learning

- **Scikit-learn** - Traditional ML
- **XGBoost/LightGBM** - Gradient boosting
- **PyTorch** - Deep learning
- **TensorFlow** - Production DL
- **Hugging Face** - NLP models

### MLOps & Production

- **FastAPI** - ML APIs
- **Streamlit** - ML apps
- **MLflow** - Experiment tracking
- **DVC** - Data version control
- **Apache Airflow** - Workflows

### Specialized Tools

- **OpenCV** - Computer vision
- **NLTK/spaCy** - NLP
- **Beautiful Soup** - Web scraping
- **Selenium** - Browser automation
- **Apache Spark** - Big data

## 📊 Performance Benchmarks

### Data Processing

- [ ] **Pandas operations**: > 1M rows/sec
- [ ] **NumPy calculations**: > 10M ops/sec
- [ ] **Memory usage**: < 50% available RAM
- [ ] **Processing time**: < 1 sec for basic ops

### Model Performance

- [ ] **Training time**: < 10 min for small models
- [ ] **Accuracy**: > 90% on validation set
- [ ] **Inference time**: < 100ms per prediction
- [ ] **Model size**: < 100MB for deployment

## 🎖️ Certificaciones de Progreso

### 🥉 Data Analyst

- [ ] EDA completo de dataset real
- [ ] 5 visualizaciones profesionales
- [ ] Statistical hypothesis testing
- [ ] Dashboard interactivo

### 🥈 Data Scientist

- [ ] 3 modelos ML desde cero
- [ ] Pipeline completo de ML
- [ ] Feature engineering avanzado
- [ ] Model deployment en producción

### 🥇 ML Engineer

- [ ] Deep learning model entrenado
- [ ] MLOps pipeline configurado
- [ ] Distributed computing setup
- [ ] Production monitoring

## 💡 Best Practices

### Data Processing

```python
# ✅ Good: Vectorized operations
df['new_col'] = df['col1'] * df['col2']

# ❌ Bad: Loops
for i in range(len(df)):
    df.loc[i, 'new_col'] = df.loc[i, 'col1'] * df.loc[i, 'col2']

# ✅ Good: Memory-efficient loading
df = pd.read_csv('large_file.csv', chunksize=10000)

# ✅ Good: Type optimization
df['category'] = df['category'].astype('category')
```

### Machine Learning

```python
# ✅ Good: Proper train/validation/test split
from sklearn.model_selection import train_test_split

X_train, X_temp, y_train, y_temp = train_test_split(X, y, test_size=0.4)
X_val, X_test, y_val, y_test = train_test_split(X_temp, y_temp, test_size=0.5)

# ✅ Good: Cross-validation
from sklearn.model_selection import cross_val_score
scores = cross_val_score(model, X_train, y_train, cv=5)

# ✅ Good: Pipeline for reproducibility
from sklearn.pipeline import Pipeline
pipeline = Pipeline([
    ('scaler', StandardScaler()),
    ('model', RandomForestClassifier())
])
```

## 📚 Recursos de Estudio

### Libros Esenciales

1. **"Python for Data Analysis"** - Wes McKinney
2. **"Hands-On Machine Learning"** - Aurélien Géron
3. **"Deep Learning"** - Ian Goodfellow
4. **"The Elements of Statistical Learning"** - Hastie et al

### Cursos Online

- **Fast.ai** - Practical deep learning
- **CS229 Stanford** - Machine learning theory
- **Kaggle Learn** - Practical skills
- **Coursera ML** - Andrew Ng's course

### Datasets para Práctica

- **Kaggle Competitions** - Real-world problems
- **UCI ML Repository** - Classic datasets
- **Papers with Code** - State-of-the-art models
- **Hugging Face Datasets** - NLP datasets

## 🎯 Proyectos Capstone

### Proyecto 1: Sistema de Trading Algorítmico

```python
# Pipeline completo de trading
class TradingSystem:
    def __init__(self):
        self.data_collector = DataCollector()
        self.feature_engineer = FeatureEngineer()
        self.model = TradingModel()
        self.backtester = Backtester()
        self.portfolio_manager = PortfolioManager()

    def run_strategy(self):
        # Data collection
        data = self.data_collector.get_market_data()

        # Feature engineering
        features = self.feature_engineer.create_features(data)

        # Predictions
        signals = self.model.predict(features)

        # Portfolio management
        trades = self.portfolio_manager.generate_trades(signals)

        return trades
```

### Proyecto 2: Computer Vision para Medicina

```python
# Sistema de diagnóstico médico
class MedicalDiagnosisSystem:
    def __init__(self):
        self.image_preprocessor = ImagePreprocessor()
        self.cnn_model = load_model('medical_diagnosis_model.h5')
        self.explainer = GradCAM(self.cnn_model)

    def diagnose(self, medical_image):
        # Preprocessing
        processed_image = self.image_preprocessor.process(medical_image)

        # Prediction
        prediction = self.cnn_model.predict(processed_image)
        diagnosis = self.interpret_prediction(prediction)

        # Explainability
        heatmap = self.explainer.generate_heatmap(processed_image)

        return {
            'diagnosis': diagnosis,
            'confidence': prediction.max(),
            'explanation': heatmap
        }
```

---

Python te abre las puertas al futuro: IA, datos, automatización. ¡Domina los datos, domina el futuro! 🐍📊✨
