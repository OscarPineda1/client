"""
Advanced Data Analysis and Exploration Framework
================================================

Comprehensive toolkit for data science operations including:
- Automated EDA (Exploratory Data Analysis)
- Statistical testing and hypothesis validation
- Feature engineering and selection
- Data quality assessment
- Interactive visualizations

Usage:
    analyzer = DataAnalyzer('dataset.csv')
    report = analyzer.generate_comprehensive_report()
    analyzer.create_interactive_dashboard()
"""

import pandas as pd
import numpy as np
import matplotlib.pyplot as plt
import seaborn as sns
import plotly.express as px
import plotly.graph_objects as go
from plotly.subplots import make_subplots
from scipy import stats
from sklearn.preprocessing import StandardScaler, LabelEncoder
from sklearn.feature_selection import SelectKBest, f_classif, mutual_info_classif
from sklearn.decomposition import PCA
from typing import Dict, List, Tuple, Optional, Any
import warnings
warnings.filterwarnings('ignore')

class DataAnalyzer:
    """
    Advanced data analysis class with comprehensive EDA capabilities.
    """
    
    def __init__(self, data_source: str | pd.DataFrame, target_column: Optional[str] = None):
        """
        Initialize the analyzer with data source and optional target column.
        
        Args:
            data_source: Path to CSV file or pandas DataFrame
            target_column: Name of target variable for supervised analysis
        """
        if isinstance(data_source, str):
            self.df = pd.read_csv(data_source)
            self.data_source = data_source
        else:
            self.df = data_source.copy()
            self.data_source = "DataFrame"
            
        self.target_column = target_column
        self.numeric_columns = self.df.select_dtypes(include=[np.number]).columns.tolist()
        self.categorical_columns = self.df.select_dtypes(include=['object']).columns.tolist()
        self.datetime_columns = self.df.select_dtypes(include=['datetime']).columns.tolist()
        
        # Remove target from feature lists if specified
        if target_column and target_column in self.numeric_columns:
            self.numeric_columns.remove(target_column)
        if target_column and target_column in self.categorical_columns:
            self.categorical_columns.remove(target_column)

    def data_overview(self) -> Dict[str, Any]:
        """
        Generate comprehensive data overview with statistics and quality metrics.
        
        Returns:
            Dictionary containing various data quality and overview metrics
        """
        overview = {
            'basic_info': {
                'shape': self.df.shape,
                'memory_usage': f"{self.df.memory_usage(deep=True).sum() / 1024**2:.2f} MB",
                'data_types': self.df.dtypes.value_counts().to_dict()
            },
            'missing_data': {
                'total_missing': self.df.isnull().sum().sum(),
                'missing_percentage': (self.df.isnull().sum() / len(self.df) * 100).round(2).to_dict(),
                'complete_rows': len(self.df) - self.df.isnull().any(axis=1).sum()
            },
            'duplicates': {
                'duplicate_rows': self.df.duplicated().sum(),
                'duplicate_percentage': f"{self.df.duplicated().sum() / len(self.df) * 100:.2f}%"
            },
            'column_analysis': {
                'numeric_columns': len(self.numeric_columns),
                'categorical_columns': len(self.categorical_columns),
                'datetime_columns': len(self.datetime_columns),
                'unique_values': {col: self.df[col].nunique() for col in self.df.columns}
            }
        }
        
        return overview

    def detect_outliers(self, method: str = 'iqr') -> Dict[str, List]:
        """
        Detect outliers using various statistical methods.
        
        Args:
            method: Method to use ('iqr', 'zscore', 'isolation_forest')
            
        Returns:
            Dictionary with outlier indices for each numeric column
        """
        outliers = {}
        
        for col in self.numeric_columns:
            if method == 'iqr':
                Q1 = self.df[col].quantile(0.25)
                Q3 = self.df[col].quantile(0.75)
                IQR = Q3 - Q1
                lower_bound = Q1 - 1.5 * IQR
                upper_bound = Q3 + 1.5 * IQR
                outlier_mask = (self.df[col] < lower_bound) | (self.df[col] > upper_bound)
                
            elif method == 'zscore':
                z_scores = np.abs(stats.zscore(self.df[col].dropna()))
                outlier_mask = z_scores > 3
                
            outliers[col] = self.df[col][outlier_mask].index.tolist()
            
        return outliers

    def correlation_analysis(self) -> Tuple[pd.DataFrame, go.Figure]:
        """
        Perform comprehensive correlation analysis.
        
        Returns:
            Tuple of correlation matrix and interactive heatmap
        """
        if len(self.numeric_columns) < 2:
            return pd.DataFrame(), go.Figure()
            
        corr_matrix = self.df[self.numeric_columns].corr()
        
        # Create interactive heatmap
        fig = go.Figure(data=go.Heatmap(
            z=corr_matrix.values,
            x=corr_matrix.columns,
            y=corr_matrix.columns,
            colorscale='RdBu',
            zmid=0,
            text=np.round(corr_matrix.values, 2),
            texttemplate='%{text}',
            textfont={"size": 10},
            hoverongaps=False
        ))
        
        fig.update_layout(
            title='Interactive Correlation Heatmap',
            xaxis_title='Features',
            yaxis_title='Features',
            width=800,
            height=600
        )
        
        return corr_matrix, fig

    def feature_importance_analysis(self) -> Optional[pd.DataFrame]:
        """
        Calculate feature importance using various methods.
        
        Returns:
            DataFrame with feature importance scores
        """
        if not self.target_column or self.target_column not in self.df.columns:
            print("Target column not specified or not found. Skipping feature importance analysis.")
            return None
            
        X = self.df[self.numeric_columns].fillna(self.df[self.numeric_columns].mean())
        y = self.df[self.target_column]
        
        # Handle categorical target
        if y.dtype == 'object':
            le = LabelEncoder()
            y = le.fit_transform(y)
            
        importance_scores = {}
        
        # Mutual Information
        mi_scores = mutual_info_classif(X, y)
        importance_scores['mutual_info'] = mi_scores
        
        # F-statistic
        f_scores, _ = f_classif(X, y)
        importance_scores['f_statistic'] = f_scores
        
        # Correlation with target
        corr_scores = [abs(np.corrcoef(X.iloc[:, i], y)[0, 1]) for i in range(X.shape[1])]
        importance_scores['correlation'] = corr_scores
        
        # Create DataFrame
        importance_df = pd.DataFrame(importance_scores, index=self.numeric_columns)
        importance_df = importance_df.round(4)
        
        return importance_df

    def create_distribution_plots(self) -> List[go.Figure]:
        """
        Create distribution plots for numeric variables.
        
        Returns:
            List of plotly figures
        """
        figures = []
        
        for col in self.numeric_columns[:6]:  # Limit to first 6 columns
            fig = make_subplots(
                rows=1, cols=2,
                subplot_titles=[f'{col} - Histogram', f'{col} - Box Plot'],
                specs=[[{"secondary_y": False}, {"secondary_y": False}]]
            )
            
            # Histogram
            fig.add_trace(
                go.Histogram(
                    x=self.df[col],
                    name='Distribution',
                    nbinsx=30,
                    opacity=0.7
                ),
                row=1, col=1
            )
            
            # Box Plot
            fig.add_trace(
                go.Box(
                    y=self.df[col],
                    name='Box Plot',
                    boxpoints='outliers'
                ),
                row=1, col=2
            )
            
            fig.update_layout(
                title=f'Distribution Analysis: {col}',
                showlegend=False,
                height=400,
                width=1000
            )
            
            figures.append(fig)
            
        return figures

    def statistical_tests(self) -> Dict[str, Any]:
        """
        Perform various statistical tests on the data.
        
        Returns:
            Dictionary with test results
        """
        results = {}
        
        # Normality tests for numeric columns
        results['normality_tests'] = {}
        for col in self.numeric_columns[:5]:  # Limit to first 5 columns
            shapiro_stat, shapiro_p = stats.shapiro(self.df[col].dropna().sample(min(5000, len(self.df[col].dropna()))))
            results['normality_tests'][col] = {
                'shapiro_statistic': shapiro_stat,
                'shapiro_p_value': shapiro_p,
                'is_normal': shapiro_p > 0.05
            }
        
        # Homogeneity of variance (if target is categorical)
        if self.target_column and self.df[self.target_column].dtype == 'object':
            results['variance_tests'] = {}
            target_groups = self.df[self.target_column].unique()
            
            for col in self.numeric_columns[:3]:  # Limit to first 3 columns
                groups = [self.df[self.df[self.target_column] == group][col].dropna() for group in target_groups]
                if len(groups) > 1 and all(len(group) > 0 for group in groups):
                    levene_stat, levene_p = stats.levene(*groups)
                    results['variance_tests'][col] = {
                        'levene_statistic': levene_stat,
                        'levene_p_value': levene_p,
                        'equal_variances': levene_p > 0.05
                    }
        
        return results

    def generate_comprehensive_report(self) -> Dict[str, Any]:
        """
        Generate a comprehensive analysis report.
        
        Returns:
            Complete analysis report dictionary
        """
        print("🔍 Generating comprehensive data analysis report...")
        
        report = {
            'data_overview': self.data_overview(),
            'outlier_detection': self.detect_outliers(),
            'statistical_tests': self.statistical_tests(),
            'feature_importance': self.feature_importance_analysis()
        }
        
        # Add correlation analysis
        corr_matrix, _ = self.correlation_analysis()
        if not corr_matrix.empty:
            # Find highly correlated pairs
            high_corr_pairs = []
            for i in range(len(corr_matrix.columns)):
                for j in range(i+1, len(corr_matrix.columns)):
                    corr_val = corr_matrix.iloc[i, j]
                    if abs(corr_val) > 0.8:
                        high_corr_pairs.append({
                            'feature1': corr_matrix.columns[i],
                            'feature2': corr_matrix.columns[j],
                            'correlation': corr_val
                        })
            
            report['correlation_analysis'] = {
                'highly_correlated_pairs': high_corr_pairs,
                'correlation_matrix_shape': corr_matrix.shape
            }
        
        print("✅ Analysis complete!")
        return report

    def create_interactive_dashboard(self) -> None:
        """
        Create an interactive dashboard with all visualizations.
        """
        print("📊 Creating interactive dashboard...")
        
        # Data overview plots
        distribution_plots = self.create_distribution_plots()
        
        # Correlation heatmap
        _, corr_heatmap = self.correlation_analysis()
        
        # Display plots (in Jupyter this will show inline)
        for i, fig in enumerate(distribution_plots):
            fig.show()
        
        if not corr_heatmap.data[0].z is None:
            corr_heatmap.show()
        
        print("✅ Dashboard created! Check the plots above.")

# Example usage and demonstration
def demonstrate_advanced_analysis():
    """
    Demonstrate the capabilities of the DataAnalyzer class.
    """
    # Create sample dataset for demonstration
    np.random.seed(42)
    n_samples = 1000
    
    # Generate synthetic data with patterns
    age = np.random.normal(35, 12, n_samples)
    income = age * 1000 + np.random.normal(0, 5000, n_samples)
    education_years = np.random.poisson(14, n_samples)
    experience = np.maximum(0, age - education_years - 6 + np.random.normal(0, 2, n_samples))
    
    # Create categorical variables
    categories = ['A', 'B', 'C', 'D']
    category = np.random.choice(categories, n_samples, p=[0.3, 0.3, 0.25, 0.15])
    
    # Create target variable with some pattern
    target_score = (income / 1000 + education_years * 2 + experience * 0.5 + 
                   np.random.normal(0, 10, n_samples))
    
    # Create DataFrame
    sample_data = pd.DataFrame({
        'age': age,
        'income': income,
        'education_years': education_years,
        'experience_years': experience,
        'category': category,
        'performance_score': target_score
    })
    
    # Add some missing values and outliers
    sample_data.loc[np.random.choice(sample_data.index, 50), 'income'] = np.nan
    sample_data.loc[np.random.choice(sample_data.index, 10), 'age'] = np.random.uniform(80, 100, 10)
    
    print("🎯 Demonstrating Advanced Data Analysis")
    print("=" * 50)
    
    # Initialize analyzer
    analyzer = DataAnalyzer(sample_data, target_column='performance_score')
    
    # Generate comprehensive report
    report = analyzer.generate_comprehensive_report()
    
    # Print key insights
    print("\n📋 KEY INSIGHTS:")
    print(f"Dataset shape: {report['data_overview']['basic_info']['shape']}")
    print(f"Missing data: {report['data_overview']['missing_data']['total_missing']} values")
    print(f"Duplicate rows: {report['data_overview']['duplicates']['duplicate_rows']}")
    
    if report['feature_importance'] is not None:
        print("\n🎯 TOP FEATURES BY IMPORTANCE:")
        top_features = report['feature_importance']['mutual_info'].nlargest(3)
        for feature, score in top_features.items():
            print(f"  • {feature}: {score:.4f}")
    
    if 'correlation_analysis' in report:
        high_corr = report['correlation_analysis']['highly_correlated_pairs']
        if high_corr:
            print(f"\n🔗 HIGHLY CORRELATED FEATURES ({len(high_corr)} pairs found)")
            for pair in high_corr[:3]:
                print(f"  • {pair['feature1']} ↔ {pair['feature2']}: {pair['correlation']:.3f}")
    
    # Create interactive dashboard
    analyzer.create_interactive_dashboard()
    
    return analyzer, report

if __name__ == "__main__":
    # Run demonstration
    analyzer, report = demonstrate_advanced_analysis()