import { Pool, PoolClient } from 'pg';
import { config } from '../config';
import { logger } from '../utils/logger';

/**
 * Advanced PostgreSQL Database Manager
 * Features:
 * - Connection pooling
 * - Transaction support
 * - Query builder patterns
 * - Migration system
 * - Performance monitoring
 */
export class DatabaseManager {
  private pool: Pool;
  private static instance: DatabaseManager;

  constructor() {
    this.pool = new Pool({
      host: config.DB_HOST,
      port: config.DB_PORT,
      database: config.DB_NAME,
      user: config.DB_USER,
      password: config.DB_PASSWORD,
      max: 20, // Maximum number of clients in the pool
      idleTimeoutMillis: 30000,
      connectionTimeoutMillis: 2000,
    });

    // Pool event handlers
    this.pool.on('connect', () => {
      logger.info('New database client connected');
    });

    this.pool.on('error', (err) => {
      logger.error('Database pool error:', err);
    });
  }

  public static getInstance(): DatabaseManager {
    if (!DatabaseManager.instance) {
      DatabaseManager.instance = new DatabaseManager();
    }
    return DatabaseManager.instance;
  }

  public async connect(): Promise<void> {
    try {
      const client = await this.pool.connect();
      await client.query('SELECT NOW()');
      client.release();
      logger.info('Database connected successfully');
    } catch (error) {
      logger.error('Database connection failed:', error);
      throw error;
    }
  }

  public async disconnect(): Promise<void> {
    try {
      await this.pool.end();
      logger.info('Database disconnected');
    } catch (error) {
      logger.error('Error disconnecting from database:', error);
      throw error;
    }
  }

  // Generic query method with performance monitoring
  public async query<T = any>(text: string, params?: any[]): Promise<T[]> {
    const start = Date.now();
    try {
      const result = await this.pool.query(text, params);
      const duration = Date.now() - start;
      
      if (duration > 1000) { // Log slow queries
        logger.warn(`Slow query detected (${duration}ms): ${text}`);
      }
      
      return result.rows;
    } catch (error) {
      logger.error('Query error:', { text, params, error });
      throw error;
    }
  }

  // Transaction wrapper
  public async withTransaction<T>(
    callback: (client: PoolClient) => Promise<T>
  ): Promise<T> {
    const client = await this.pool.connect();
    
    try {
      await client.query('BEGIN');
      const result = await callback(client);
      await client.query('COMMIT');
      return result;
    } catch (error) {
      await client.query('ROLLBACK');
      throw error;
    } finally {
      client.release();
    }
  }

  // Advanced query builder
  public queryBuilder() {
    return new QueryBuilder(this);
  }
}

/**
 * Query Builder for complex SQL operations
 */
export class QueryBuilder {
  private selectFields: string[] = ['*'];
  private fromTable: string = '';
  private whereConditions: string[] = [];
  private joinClauses: string[] = [];
  private orderByFields: string[] = [];
  private limitValue: number | null = null;
  private offsetValue: number | null = null;
  private params: any[] = [];
  private paramIndex: number = 1;

  constructor(private db: DatabaseManager) {}

  public select(fields: string | string[]): this {
    this.selectFields = Array.isArray(fields) ? fields : [fields];
    return this;
  }

  public from(table: string): this {
    this.fromTable = table;
    return this;
  }

  public where(condition: string, value?: any): this {
    if (value !== undefined) {
      this.whereConditions.push(condition.replace('?', `$${this.paramIndex}`));
      this.params.push(value);
      this.paramIndex++;
    } else {
      this.whereConditions.push(condition);
    }
    return this;
  }

  public join(table: string, condition: string): this {
    this.joinClauses.push(`JOIN ${table} ON ${condition}`);
    return this;
  }

  public leftJoin(table: string, condition: string): this {
    this.joinClauses.push(`LEFT JOIN ${table} ON ${condition}`);
    return this;
  }

  public orderBy(field: string, direction: 'ASC' | 'DESC' = 'ASC'): this {
    this.orderByFields.push(`${field} ${direction}`);
    return this;
  }

  public limit(count: number): this {
    this.limitValue = count;
    return this;
  }

  public offset(count: number): this {
    this.offsetValue = count;
    return this;
  }

  public async execute<T = any>(): Promise<T[]> {
    const query = this.buildQuery();
    return this.db.query<T>(query, this.params);
  }

  public async first<T = any>(): Promise<T | null> {
    this.limit(1);
    const results = await this.execute<T>();
    return results.length > 0 ? results[0] : null;
  }

  private buildQuery(): string {
    let query = `SELECT ${this.selectFields.join(', ')} FROM ${this.fromTable}`;
    
    if (this.joinClauses.length > 0) {
      query += ` ${this.joinClauses.join(' ')}`;
    }
    
    if (this.whereConditions.length > 0) {
      query += ` WHERE ${this.whereConditions.join(' AND ')}`;
    }
    
    if (this.orderByFields.length > 0) {
      query += ` ORDER BY ${this.orderByFields.join(', ')}`;
    }
    
    if (this.limitValue !== null) {
      query += ` LIMIT ${this.limitValue}`;
    }
    
    if (this.offsetValue !== null) {
      query += ` OFFSET ${this.offsetValue}`;
    }
    
    return query;
  }
}