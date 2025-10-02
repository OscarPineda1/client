import winston from 'winston';
import { config } from '../config';

/**
 * Advanced logging system with multiple transports
 * Features:
 * - Multiple log levels
 * - File rotation
 * - Structured logging
 * - Performance tracking
 * - Error tracking
 */

const logFormat = winston.format.combine(
  winston.format.timestamp({ format: 'YYYY-MM-DD HH:mm:ss' }),
  winston.format.errors({ stack: true }),
  winston.format.json(),
  winston.format.prettyPrint()
);

const consoleFormat = winston.format.combine(
  winston.format.colorize(),
  winston.format.timestamp({ format: 'HH:mm:ss' }),
  winston.format.printf(({ timestamp, level, message, ...meta }) => {
    let logMessage = `[${timestamp}] ${level}: ${message}`;
    if (Object.keys(meta).length > 0) {
      logMessage += `\n${JSON.stringify(meta, null, 2)}`;
    }
    return logMessage;
  })
);

export const logger = winston.createLogger({
  level: config.NODE_ENV === 'production' ? 'info' : 'debug',
  format: logFormat,
  defaultMeta: { service: 'typescript-server' },
  transports: [
    // Console transport
    new winston.transports.Console({
      format: consoleFormat,
      level: config.NODE_ENV === 'production' ? 'info' : 'debug'
    }),
    
    // File transport for errors
    new winston.transports.File({
      filename: 'logs/error.log',
      level: 'error',
      maxsize: 5242880, // 5MB
      maxFiles: 5
    }),
    
    // File transport for all logs
    new winston.transports.File({
      filename: 'logs/combined.log',
      maxsize: 5242880, // 5MB
      maxFiles: 5
    })
  ],
  
  // Handle uncaught exceptions
  exceptionHandlers: [
    new winston.transports.File({ filename: 'logs/exceptions.log' })
  ],
  
  // Handle unhandled promise rejections
  rejectionHandlers: [
    new winston.transports.File({ filename: 'logs/rejections.log' })
  ]
});

// Performance tracking utility
export class PerformanceTracker {
  private startTime: number;
  private operation: string;

  constructor(operation: string) {
    this.operation = operation;
    this.startTime = Date.now();
    logger.debug(`Starting operation: ${operation}`);
  }

  public end(additionalInfo?: any): void {
    const duration = Date.now() - this.startTime;
    logger.info(`Operation completed: ${this.operation}`, {
      duration: `${duration}ms`,
      ...additionalInfo
    });
  }
}

// Structured error logging
export class ErrorLogger {
  public static logError(error: Error, context?: any): void {
    logger.error('Application error occurred', {
      name: error.name,
      message: error.message,
      stack: error.stack,
      context
    });
  }

  public static logDatabaseError(error: Error, query?: string, params?: any[]): void {
    logger.error('Database error occurred', {
      name: error.name,
      message: error.message,
      stack: error.stack,
      query,
      params
    });
  }

  public static logAuthError(error: Error, userId?: string, action?: string): void {
    logger.warn('Authentication/Authorization error', {
      name: error.name,
      message: error.message,
      userId,
      action,
      timestamp: new Date().toISOString()
    });
  }
}