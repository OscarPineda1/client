import { Request, Response, NextFunction } from 'express';
import { logger, ErrorLogger } from '../utils/logger';

/**
 * Advanced error handling middleware
 * Features:
 * - Structured error responses
 * - Error logging with context
 * - Development vs production error details
 * - Custom error types
 */

export class AppError extends Error {
  public statusCode: number;
  public isOperational: boolean;
  public code?: string;

  constructor(
    message: string,
    statusCode: number = 500,
    isOperational: boolean = true,
    code?: string
  ) {
    super(message);
    this.statusCode = statusCode;
    this.isOperational = isOperational;
    this.code = code;

    Error.captureStackTrace(this, this.constructor);
  }
}

export class ValidationError extends AppError {
  public details: any;

  constructor(message: string, details: any) {
    super(message, 400, true, 'VALIDATION_ERROR');
    this.details = details;
  }
}

export class DatabaseError extends AppError {
  constructor(message: string, originalError?: Error) {
    super(message, 500, true, 'DATABASE_ERROR');
    if (originalError) {
      this.stack = originalError.stack;
    }
  }
}

export class AuthenticationError extends AppError {
  constructor(message: string = 'Authentication failed') {
    super(message, 401, true, 'AUTH_ERROR');
  }
}

export class AuthorizationError extends AppError {
  constructor(message: string = 'Insufficient permissions') {
    super(message, 403, true, 'AUTHORIZATION_ERROR');
  }
}

// Main error handler
export const errorHandler = (
  error: Error,
  req: Request,
  res: Response,
  next: NextFunction
): void => {
  let appError: AppError;

  // Convert known errors to AppError
  if (error instanceof AppError) {
    appError = error;
  } else {
    // Handle unknown errors
    appError = new AppError(
      'Something went wrong',
      500,
      false
    );
  }

  // Log the error
  ErrorLogger.logError(error, {
    url: req.url,
    method: req.method,
    ip: req.ip,
    userAgent: req.get('User-Agent'),
    userId: (req as any).user?.id
  });

  // Send error response
  const errorResponse: any = {
    status: 'error',
    statusCode: appError.statusCode,
    message: appError.message,
    timestamp: new Date().toISOString(),
    path: req.path
  };

  // Add error code if available
  if (appError.code) {
    errorResponse.code = appError.code;
  }

  // Add details for validation errors
  if (appError instanceof ValidationError) {
    errorResponse.details = appError.details;
  }

  // Add stack trace in development
  if (process.env.NODE_ENV === 'development') {
    errorResponse.stack = appError.stack;
  }

  res.status(appError.statusCode).json(errorResponse);
};

// Async error wrapper
export const asyncHandler = (fn: Function) => {
  return (req: Request, res: Response, next: NextFunction) => {
    Promise.resolve(fn(req, res, next)).catch(next);
  };
};

// 404 handler
export const notFound = (req: Request, res: Response, next: NextFunction): void => {
  const error = new AppError(`Route ${req.originalUrl} not found`, 404);
  next(error);
};