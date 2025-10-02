import { createClient, RedisClientType } from 'redis';
import { config } from '../config';
import { logger, ErrorLogger } from '../utils/logger';

/**
 * Advanced Redis Cache Manager
 * Features:
 * - Connection management
 * - Automatic retry logic
 * - Performance monitoring
 * - Common cache patterns
 * - TTL management
 */
export class RedisManager {
  private client: RedisClientType;
  private isConnected: boolean = false;
  private static instance: RedisManager;

  constructor() {
    this.client = createClient({
      url: `redis://:${config.REDIS_PASSWORD}@${config.REDIS_HOST}:${config.REDIS_PORT}`,
      socket: {
        reconnectStrategy: (retries) => {
          if (retries > 10) {
            return new Error('Redis connection failed after 10 retries');
          }
          return Math.min(retries * 50, 500);
        }
      }
    });

    this.setupEventHandlers();
  }

  public static getInstance(): RedisManager {
    if (!RedisManager.instance) {
      RedisManager.instance = new RedisManager();
    }
    return RedisManager.instance;
  }

  private setupEventHandlers(): void {
    this.client.on('connect', () => {
      logger.info('Redis client connected');
    });

    this.client.on('ready', () => {
      this.isConnected = true;
      logger.info('Redis client ready');
    });

    this.client.on('error', (error) => {
      this.isConnected = false;
      ErrorLogger.logError(error, { service: 'redis' });
    });

    this.client.on('end', () => {
      this.isConnected = false;
      logger.info('Redis client disconnected');
    });
  }

  public async connect(): Promise<void> {
    try {
      await this.client.connect();
      logger.info('Redis connection established');
    } catch (error) {
      logger.error('Failed to connect to Redis:', error);
      throw error;
    }
  }

  public async disconnect(): Promise<void> {
    try {
      await this.client.quit();
      this.isConnected = false;
      logger.info('Redis connection closed');
    } catch (error) {
      logger.error('Error closing Redis connection:', error);
      throw error;
    }
  }

  // Basic operations
  public async get(key: string): Promise<string | null> {
    try {
      return await this.client.get(key);
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'get', key });
      return null;
    }
  }

  public async set(key: string, value: string): Promise<boolean> {
    try {
      await this.client.set(key, value);
      return true;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'set', key });
      return false;
    }
  }

  public async setWithExpiry(key: string, value: string, ttlSeconds: number): Promise<boolean> {
    try {
      await this.client.setEx(key, ttlSeconds, value);
      return true;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'setWithExpiry', key, ttl: ttlSeconds });
      return false;
    }
  }

  public async delete(key: string): Promise<boolean> {
    try {
      const result = await this.client.del(key);
      return result > 0;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'delete', key });
      return false;
    }
  }

  public async exists(key: string): Promise<boolean> {
    try {
      const result = await this.client.exists(key);
      return result > 0;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'exists', key });
      return false;
    }
  }

  // Advanced operations
  public async increment(key: string, ttlSeconds?: number): Promise<number> {
    try {
      const result = await this.client.incr(key);
      if (ttlSeconds && result === 1) {
        await this.client.expire(key, ttlSeconds);
      }
      return result;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'increment', key });
      return 0;
    }
  }

  public async getHash(key: string): Promise<Record<string, string> | null> {
    try {
      return await this.client.hGetAll(key);
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'getHash', key });
      return null;
    }
  }

  public async setHash(key: string, hash: Record<string, string>): Promise<boolean> {
    try {
      await this.client.hSet(key, hash);
      return true;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'setHash', key });
      return false;
    }
  }

  public async addToSet(key: string, member: string): Promise<boolean> {
    try {
      await this.client.sAdd(key, member);
      return true;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'addToSet', key });
      return false;
    }
  }

  public async getSetMembers(key: string): Promise<string[]> {
    try {
      return await this.client.sMembers(key);
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'getSetMembers', key });
      return [];
    }
  }

  // Cache patterns
  public async getOrSetCache<T>(
    key: string,
    fetcher: () => Promise<T>,
    ttlSeconds: number = 3600
  ): Promise<T> {
    const cached = await this.get(key);
    
    if (cached) {
      try {
        return JSON.parse(cached);
      } catch (error) {
        // If parsing fails, continue to fetch fresh data
      }
    }

    const freshData = await fetcher();
    await this.setWithExpiry(key, JSON.stringify(freshData), ttlSeconds);
    return freshData;
  }

  public async invalidatePattern(pattern: string): Promise<number> {
    try {
      const keys = await this.client.keys(pattern);
      if (keys.length > 0) {
        return await this.client.del(keys);
      }
      return 0;
    } catch (error) {
      ErrorLogger.logError(error as Error, { operation: 'invalidatePattern', pattern });
      return 0;
    }
  }

  // Health check
  public async ping(): Promise<boolean> {
    try {
      const result = await this.client.ping();
      return result === 'PONG';
    } catch (error) {
      return false;
    }
  }

  public isHealthy(): boolean {
    return this.isConnected;
  }
}