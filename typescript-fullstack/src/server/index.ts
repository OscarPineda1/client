import express from 'express';
import helmet from 'helmet';
import cors from 'cors';
import compression from 'compression';
import morgan from 'morgan';
import rateLimit from 'express-rate-limit';
import { Server } from 'socket.io';
import { createServer } from 'http';
import { config } from './config';
import { logger } from './utils/logger';
import { errorHandler } from './middleware/errorHandler';
import { authRoutes } from './routes/auth';
import { userRoutes } from './routes/users';
import { wsHandler } from './websocket/handler';
import { DatabaseManager } from './database/manager';
import { RedisManager } from './cache/redis';

/**
 * Advanced Express.js Server with TypeScript
 * Features:
 * - Authentication & Authorization
 * - Real-time WebSocket communication
 * - Redis caching
 * - PostgreSQL database
 * - Rate limiting
 * - Comprehensive logging
 * - Error handling
 * - Security middleware
 */
class Application {
  private app: express.Application;
  private server: any;
  private io: Server;
  private db: DatabaseManager;
  private redis: RedisManager;

  constructor() {
    this.app = express();
    this.server = createServer(this.app);
    this.io = new Server(this.server, {
      cors: {
        origin: config.CLIENT_URL,
        methods: ['GET', 'POST']
      }
    });
    this.db = new DatabaseManager();
    this.redis = new RedisManager();
  }

  private setupMiddleware(): void {
    // Security
    this.app.use(helmet());
    this.app.use(cors({
      origin: config.CLIENT_URL,
      credentials: true
    }));

    // Rate limiting
    const limiter = rateLimit({
      windowMs: 15 * 60 * 1000, // 15 minutes
      max: 100, // Limit each IP to 100 requests per windowMs
      message: 'Too many requests from this IP'
    });
    this.app.use(limiter);

    // Compression and parsing
    this.app.use(compression());
    this.app.use(express.json({ limit: '10mb' }));
    this.app.use(express.urlencoded({ extended: true }));

    // Logging
    this.app.use(morgan('combined', {
      stream: { write: (message) => logger.info(message.trim()) }
    }));
  }

  private setupRoutes(): void {
    // Health check
    this.app.get('/health', (req, res) => {
      res.json({ 
        status: 'OK', 
        timestamp: new Date().toISOString(),
        uptime: process.uptime()
      });
    });

    // API routes
    this.app.use('/api/auth', authRoutes);
    this.app.use('/api/users', userRoutes);

    // WebSocket setup
    wsHandler(this.io);

    // Error handling
    this.app.use(errorHandler);
  }

  public async start(): Promise<void> {
    try {
      // Initialize database and cache
      await this.db.connect();
      await this.redis.connect();

      // Setup middleware and routes
      this.setupMiddleware();
      this.setupRoutes();

      // Start server
      this.server.listen(config.PORT, () => {
        logger.info(`🚀 Server running on port ${config.PORT}`);
        logger.info(`📊 Environment: ${config.NODE_ENV}`);
        logger.info(`🔗 Database: Connected`);
        logger.info(`🔴 Redis: Connected`);
      });

      // Graceful shutdown
      process.on('SIGTERM', () => this.shutdown());
      process.on('SIGINT', () => this.shutdown());

    } catch (error) {
      logger.error('Failed to start server:', error);
      process.exit(1);
    }
  }

  private async shutdown(): Promise<void> {
    logger.info('Shutting down server...');
    
    try {
      this.server.close();
      await this.db.disconnect();
      await this.redis.disconnect();
      logger.info('Server shutdown complete');
      process.exit(0);
    } catch (error) {
      logger.error('Error during shutdown:', error);
      process.exit(1);
    }
  }
}

// Start the application
const app = new Application();
app.start().catch((error) => {
  logger.error('Failed to start application:', error);
  process.exit(1);
});

export { Application };