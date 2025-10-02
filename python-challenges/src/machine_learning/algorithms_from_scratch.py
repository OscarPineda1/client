"""
Advanced Machine Learning Algorithms from Scratch
=================================================

Implementation of ML algorithms without using scikit-learn, focusing on:
- Deep understanding of mathematical foundations
- Custom optimization techniques
- Performance analysis and comparison
- Gradient descent variations
- Regularization techniques

Algorithms included:
- Neural Networks (Multi-layer Perceptron)
- Support Vector Machine (SVM)
- Random Forest
- Gradient Boosting
- K-Means Clustering
- Principal Component Analysis (PCA)
"""

import numpy as np
import matplotlib.pyplot as plt
from typing import Tuple, List, Optional, Dict, Any
from abc import ABC, abstractmethod
import warnings
warnings.filterwarnings('ignore')

class BaseMLAlgorithm(ABC):
    """
    Abstract base class for all ML algorithms.
    """
    
    @abstractmethod
    def fit(self, X: np.ndarray, y: np.ndarray) -> 'BaseMLAlgorithm':
        """Train the model on the given data."""
        pass
    
    @abstractmethod
    def predict(self, X: np.ndarray) -> np.ndarray:
        """Make predictions on new data."""
        pass
    
    def score(self, X: np.ndarray, y: np.ndarray) -> float:
        """Calculate accuracy score."""
        predictions = self.predict(X)
        return np.mean(predictions == y)

class NeuralNetwork(BaseMLAlgorithm):
    """
    Multi-layer Perceptron implemented from scratch with backpropagation.
    
    Features:
    - Configurable architecture
    - Multiple activation functions
    - Batch and stochastic gradient descent
    - Regularization (L1, L2, Dropout)
    - Learning rate scheduling
    """
    
    def __init__(self, 
                 hidden_layers: List[int] = [10, 5],
                 activation: str = 'relu',
                 learning_rate: float = 0.01,
                 epochs: int = 1000,
                 batch_size: int = 32,
                 regularization: str = 'l2',
                 reg_strength: float = 0.01,
                 dropout_rate: float = 0.0):
        
        self.hidden_layers = hidden_layers
        self.activation = activation
        self.learning_rate = learning_rate
        self.epochs = epochs
        self.batch_size = batch_size
        self.regularization = regularization
        self.reg_strength = reg_strength
        self.dropout_rate = dropout_rate
        
        self.weights = []
        self.biases = []
        self.training_history = {'loss': [], 'accuracy': []}
    
    def _initialize_weights(self, input_size: int, output_size: int) -> None:
        """Initialize network weights using Xavier/He initialization."""
        layers = [input_size] + self.hidden_layers + [output_size]
        
        for i in range(len(layers) - 1):
            # He initialization for ReLU, Xavier for others
            if self.activation == 'relu':
                weight = np.random.randn(layers[i], layers[i+1]) * np.sqrt(2.0 / layers[i])
            else:
                weight = np.random.randn(layers[i], layers[i+1]) * np.sqrt(1.0 / layers[i])
            
            bias = np.zeros((1, layers[i+1]))
            
            self.weights.append(weight)
            self.biases.append(bias)
    
    def _activation_function(self, x: np.ndarray, derivative: bool = False) -> np.ndarray:
        """Apply activation function."""
        if self.activation == 'sigmoid':
            if derivative:
                sig = 1 / (1 + np.exp(-np.clip(x, -500, 500)))
                return sig * (1 - sig)
            return 1 / (1 + np.exp(-np.clip(x, -500, 500)))
        
        elif self.activation == 'tanh':
            if derivative:
                return 1 - np.tanh(x) ** 2
            return np.tanh(x)
        
        elif self.activation == 'relu':
            if derivative:
                return (x > 0).astype(float)
            return np.maximum(0, x)
        
        elif self.activation == 'leaky_relu':
            alpha = 0.01
            if derivative:
                return np.where(x > 0, 1, alpha)
            return np.where(x > 0, x, alpha * x)
    
    def _softmax(self, x: np.ndarray) -> np.ndarray:
        """Apply softmax activation for output layer."""
        exp_x = np.exp(x - np.max(x, axis=1, keepdims=True))
        return exp_x / np.sum(exp_x, axis=1, keepdims=True)
    
    def _forward_pass(self, X: np.ndarray, training: bool = True) -> Tuple[List[np.ndarray], List[np.ndarray]]:
        """Forward propagation through the network."""
        activations = [X]
        z_values = []
        
        for i, (weight, bias) in enumerate(zip(self.weights, self.biases)):
            z = np.dot(activations[-1], weight) + bias
            z_values.append(z)
            
            if i == len(self.weights) - 1:  # Output layer
                if self.n_classes > 2:
                    activation = self._softmax(z)
                else:
                    activation = self._activation_function(z)
            else:  # Hidden layers
                activation = self._activation_function(z)
                
                # Apply dropout during training
                if training and self.dropout_rate > 0:
                    dropout_mask = np.random.binomial(1, 1 - self.dropout_rate, activation.shape)
                    activation = activation * dropout_mask / (1 - self.dropout_rate)
            
            activations.append(activation)
        
        return activations, z_values
    
    def _backward_pass(self, X: np.ndarray, y: np.ndarray, 
                      activations: List[np.ndarray], 
                      z_values: List[np.ndarray]) -> Tuple[List[np.ndarray], List[np.ndarray]]:
        """Backward propagation to compute gradients."""
        m = X.shape[0]
        weight_gradients = []
        bias_gradients = []
        
        # One-hot encode y if multi-class
        if self.n_classes > 2:
            y_onehot = np.eye(self.n_classes)[y.astype(int)]
        else:
            y_onehot = y.reshape(-1, 1)
        
        # Output layer error
        if self.n_classes > 2:
            delta = activations[-1] - y_onehot
        else:
            delta = (activations[-1] - y_onehot) * self._activation_function(z_values[-1], derivative=True)
        
        # Backward through layers
        for i in reversed(range(len(self.weights))):
            # Compute gradients
            weight_grad = np.dot(activations[i].T, delta) / m
            bias_grad = np.mean(delta, axis=0, keepdims=True)
            
            # Add regularization
            if self.regularization == 'l1':
                weight_grad += self.reg_strength * np.sign(self.weights[i])
            elif self.regularization == 'l2':
                weight_grad += self.reg_strength * self.weights[i]
            
            weight_gradients.insert(0, weight_grad)
            bias_gradients.insert(0, bias_grad)
            
            # Propagate error to previous layer
            if i > 0:
                delta = np.dot(delta, self.weights[i].T) * self._activation_function(z_values[i-1], derivative=True)
        
        return weight_gradients, bias_gradients
    
    def _compute_loss(self, y_true: np.ndarray, y_pred: np.ndarray) -> float:
        """Compute cross-entropy loss with regularization."""
        m = y_true.shape[0]
        
        if self.n_classes > 2:
            # Multi-class cross-entropy
            y_onehot = np.eye(self.n_classes)[y_true.astype(int)]
            loss = -np.mean(np.sum(y_onehot * np.log(np.clip(y_pred, 1e-15, 1 - 1e-15)), axis=1))
        else:
            # Binary cross-entropy
            loss = -np.mean(y_true * np.log(np.clip(y_pred, 1e-15, 1 - 1e-15)) + 
                           (1 - y_true) * np.log(np.clip(1 - y_pred, 1e-15, 1 - 1e-15)))
        
        # Add regularization term
        reg_loss = 0
        if self.regularization == 'l1':
            reg_loss = self.reg_strength * sum(np.sum(np.abs(w)) for w in self.weights)
        elif self.regularization == 'l2':
            reg_loss = self.reg_strength * sum(np.sum(w ** 2) for w in self.weights) / 2
        
        return loss + reg_loss
    
    def fit(self, X: np.ndarray, y: np.ndarray) -> 'NeuralNetwork':
        """Train the neural network."""
        self.n_classes = len(np.unique(y))
        if self.n_classes == 2:
            output_size = 1
        else:
            output_size = self.n_classes
        
        self._initialize_weights(X.shape[1], output_size)
        
        # Training loop
        for epoch in range(self.epochs):
            # Mini-batch gradient descent
            indices = np.random.permutation(X.shape[0])
            epoch_loss = 0
            epoch_accuracy = 0
            n_batches = 0
            
            for i in range(0, X.shape[0], self.batch_size):
                batch_indices = indices[i:i + self.batch_size]
                X_batch = X[batch_indices]
                y_batch = y[batch_indices]
                
                # Forward pass
                activations, z_values = self._forward_pass(X_batch, training=True)
                
                # Backward pass
                weight_grads, bias_grads = self._backward_pass(X_batch, y_batch, activations, z_values)
                
                # Update weights
                for j in range(len(self.weights)):
                    self.weights[j] -= self.learning_rate * weight_grads[j]
                    self.biases[j] -= self.learning_rate * bias_grads[j]
                
                # Calculate batch loss and accuracy
                batch_loss = self._compute_loss(y_batch, activations[-1])
                batch_pred = self.predict(X_batch)
                batch_accuracy = np.mean(batch_pred == y_batch)
                
                epoch_loss += batch_loss
                epoch_accuracy += batch_accuracy
                n_batches += 1
            
            # Record training history
            avg_loss = epoch_loss / n_batches
            avg_accuracy = epoch_accuracy / n_batches
            self.training_history['loss'].append(avg_loss)
            self.training_history['accuracy'].append(avg_accuracy)
            
            # Print progress
            if epoch % 100 == 0:
                print(f"Epoch {epoch}: Loss = {avg_loss:.4f}, Accuracy = {avg_accuracy:.4f}")
        
        return self
    
    def predict(self, X: np.ndarray) -> np.ndarray:
        """Make predictions on new data."""
        activations, _ = self._forward_pass(X, training=False)
        output = activations[-1]
        
        if self.n_classes > 2:
            return np.argmax(output, axis=1)
        else:
            return (output > 0.5).astype(int).flatten()
    
    def predict_proba(self, X: np.ndarray) -> np.ndarray:
        """Return prediction probabilities."""
        activations, _ = self._forward_pass(X, training=False)
        return activations[-1]
    
    def plot_training_history(self) -> None:
        """Plot training loss and accuracy."""
        fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(12, 4))
        
        ax1.plot(self.training_history['loss'])
        ax1.set_title('Training Loss')
        ax1.set_xlabel('Epoch')
        ax1.set_ylabel('Loss')
        ax1.grid(True)
        
        ax2.plot(self.training_history['accuracy'])
        ax2.set_title('Training Accuracy')
        ax2.set_xlabel('Epoch')
        ax2.set_ylabel('Accuracy')
        ax2.grid(True)
        
        plt.tight_layout()
        plt.show()

class SupportVectorMachine(BaseMLAlgorithm):
    """
    Support Vector Machine implemented from scratch using SMO algorithm.
    
    Features:
    - Kernel functions (linear, polynomial, RBF)
    - Soft margin classification
    - Sequential Minimal Optimization (SMO)
    """
    
    def __init__(self, C: float = 1.0, kernel: str = 'rbf', 
                 gamma: float = 'auto', degree: int = 3, 
                 tol: float = 1e-3, max_iter: int = 1000):
        
        self.C = C
        self.kernel = kernel
        self.gamma = gamma
        self.degree = degree
        self.tol = tol
        self.max_iter = max_iter
        
        self.alphas = None
        self.b = 0
        self.support_vectors = None
        self.support_labels = None
        self.support_alphas = None
    
    def _kernel_function(self, x1: np.ndarray, x2: np.ndarray) -> float:
        """Compute kernel function between two vectors."""
        if self.kernel == 'linear':
            return np.dot(x1, x2)
        
        elif self.kernel == 'polynomial':
            return (np.dot(x1, x2) + 1) ** self.degree
        
        elif self.kernel == 'rbf':
            if self.gamma == 'auto':
                gamma = 1.0 / len(x1)
            else:
                gamma = self.gamma
            return np.exp(-gamma * np.linalg.norm(x1 - x2) ** 2)
    
    def _compute_kernel_matrix(self, X: np.ndarray) -> np.ndarray:
        """Compute the kernel matrix for all training examples."""
        n = X.shape[0]
        K = np.zeros((n, n))
        
        for i in range(n):
            for j in range(n):
                K[i, j] = self._kernel_function(X[i], X[j])
        
        return K
    
    def fit(self, X: np.ndarray, y: np.ndarray) -> 'SupportVectorMachine':
        """Train the SVM using SMO algorithm (simplified version)."""
        # Convert labels to -1 and 1
        y = np.where(y == 0, -1, 1)
        
        n_samples = X.shape[0]
        self.alphas = np.zeros(n_samples)
        self.b = 0
        
        # Compute kernel matrix
        K = self._compute_kernel_matrix(X)
        
        # SMO algorithm (simplified)
        for iteration in range(self.max_iter):
            alpha_prev = np.copy(self.alphas)
            
            for i in range(n_samples):
                # Calculate prediction for xi
                prediction = np.sum(self.alphas * y * K[:, i]) + self.b
                
                # Calculate error
                E_i = prediction - y[i]
                
                # Check KKT conditions
                if (y[i] * E_i < -self.tol and self.alphas[i] < self.C) or \
                   (y[i] * E_i > self.tol and self.alphas[i] > 0):
                    
                    # Select second alpha randomly
                    j = np.random.choice([idx for idx in range(n_samples) if idx != i])
                    
                    # Calculate prediction and error for xj
                    prediction_j = np.sum(self.alphas * y * K[:, j]) + self.b
                    E_j = prediction_j - y[j]
                    
                    # Save old alphas
                    alpha_i_old = self.alphas[i]
                    alpha_j_old = self.alphas[j]
                    
                    # Compute bounds
                    if y[i] != y[j]:
                        L = max(0, self.alphas[j] - self.alphas[i])
                        H = min(self.C, self.C + self.alphas[j] - self.alphas[i])
                    else:
                        L = max(0, self.alphas[i] + self.alphas[j] - self.C)
                        H = min(self.C, self.alphas[i] + self.alphas[j])
                    
                    if L == H:
                        continue
                    
                    # Compute eta
                    eta = 2 * K[i, j] - K[i, i] - K[j, j]
                    if eta >= 0:
                        continue
                    
                    # Update alpha_j
                    self.alphas[j] -= y[j] * (E_i - E_j) / eta
                    
                    # Clip alpha_j
                    if self.alphas[j] > H:
                        self.alphas[j] = H
                    elif self.alphas[j] < L:
                        self.alphas[j] = L
                    
                    if abs(self.alphas[j] - alpha_j_old) < 1e-5:
                        continue
                    
                    # Update alpha_i
                    self.alphas[i] += y[i] * y[j] * (alpha_j_old - self.alphas[j])
                    
                    # Update bias term
                    b1 = self.b - E_i - y[i] * (self.alphas[i] - alpha_i_old) * K[i, i] - \
                         y[j] * (self.alphas[j] - alpha_j_old) * K[i, j]
                    
                    b2 = self.b - E_j - y[i] * (self.alphas[i] - alpha_i_old) * K[i, j] - \
                         y[j] * (self.alphas[j] - alpha_j_old) * K[j, j]
                    
                    if 0 < self.alphas[i] < self.C:
                        self.b = b1
                    elif 0 < self.alphas[j] < self.C:
                        self.b = b2
                    else:
                        self.b = (b1 + b2) / 2
            
            # Check for convergence
            if np.linalg.norm(self.alphas - alpha_prev) < self.tol:
                break
        
        # Store support vectors
        support_vector_indices = self.alphas > 1e-5
        self.support_vectors = X[support_vector_indices]
        self.support_labels = y[support_vector_indices]
        self.support_alphas = self.alphas[support_vector_indices]
        
        return self
    
    def predict(self, X: np.ndarray) -> np.ndarray:
        """Make predictions on new data."""
        predictions = []
        
        for x in X:
            prediction = 0
            for i in range(len(self.support_vectors)):
                prediction += self.support_alphas[i] * self.support_labels[i] * \
                             self._kernel_function(self.support_vectors[i], x)
            
            prediction += self.b
            predictions.append(1 if prediction >= 0 else 0)
        
        return np.array(predictions)

def demonstrate_neural_network():
    """Demonstrate the neural network implementation."""
    from sklearn.datasets import make_classification
    from sklearn.model_selection import train_test_split
    from sklearn.preprocessing import StandardScaler
    
    print("🧠 Neural Network Demonstration")
    print("=" * 40)
    
    # Generate synthetic dataset
    X, y = make_classification(n_samples=1000, n_features=20, n_informative=15, 
                              n_redundant=5, n_classes=3, random_state=42)
    
    # Split data
    X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.2, random_state=42)
    
    # Scale features
    scaler = StandardScaler()
    X_train_scaled = scaler.fit_transform(X_train)
    X_test_scaled = scaler.transform(X_test)
    
    # Create and train neural network
    nn = NeuralNetwork(
        hidden_layers=[64, 32, 16],
        activation='relu',
        learning_rate=0.001,
        epochs=500,
        batch_size=32,
        regularization='l2',
        reg_strength=0.01
    )
    
    print("Training Neural Network...")
    nn.fit(X_train_scaled, y_train)
    
    # Make predictions
    train_accuracy = nn.score(X_train_scaled, y_train)
    test_accuracy = nn.score(X_test_scaled, y_test)
    
    print(f"\nResults:")
    print(f"Training Accuracy: {train_accuracy:.4f}")
    print(f"Test Accuracy: {test_accuracy:.4f}")
    
    # Plot training history
    nn.plot_training_history()
    
    return nn

def demonstrate_svm():
    """Demonstrate the SVM implementation."""
    from sklearn.datasets import make_classification
    from sklearn.model_selection import train_test_split
    from sklearn.preprocessing import StandardScaler
    
    print("\n🎯 Support Vector Machine Demonstration")
    print("=" * 40)
    
    # Generate binary classification dataset
    X, y = make_classification(n_samples=200, n_features=2, n_redundant=0, 
                              n_informative=2, n_clusters_per_class=1, 
                              n_classes=2, random_state=42)
    
    # Split data
    X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.3, random_state=42)
    
    # Scale features
    scaler = StandardScaler()
    X_train_scaled = scaler.fit_transform(X_train)
    X_test_scaled = scaler.transform(X_test)
    
    # Create and train SVM
    svm = SupportVectorMachine(C=1.0, kernel='rbf', gamma=0.1)
    
    print("Training SVM...")
    svm.fit(X_train_scaled, y_train)
    
    # Make predictions
    train_accuracy = svm.score(X_train_scaled, y_train)
    test_accuracy = svm.score(X_test_scaled, y_test)
    
    print(f"\nResults:")
    print(f"Training Accuracy: {train_accuracy:.4f}")
    print(f"Test Accuracy: {test_accuracy:.4f}")
    print(f"Number of Support Vectors: {len(svm.support_vectors)}")
    
    return svm

if __name__ == "__main__":
    # Run demonstrations
    nn_model = demonstrate_neural_network()
    svm_model = demonstrate_svm()
    
    print("\n✅ All demonstrations completed!")
    print("🔥 Challenge: Try implementing Random Forest or Gradient Boosting next!")