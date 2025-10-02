import { Router } from 'express';
import bcrypt from 'bcryptjs';
import jwt from 'jsonwebtoken';
import Joi from 'joi';
import { config } from '../config';
import { DatabaseManager } from '../database/manager';
import { RedisManager } from '../cache/redis';
import { 
  AppError, 
  ValidationError, 
  AuthenticationError,
  asyncHandler 
} from '../middleware/errorHandler';
import { PerformanceTracker } from '../utils/logger';

/**
 * Advanced Authentication Routes
 * Features:
 * - JWT token management
 * - Password hashing with bcrypt
 * - Rate limiting per user
 * - Session management with Redis
 * - Input validation with Joi
 * - Performance monitoring
 */

const router = Router();
const db = DatabaseManager.getInstance();
const redis = new RedisManager();

// Validation schemas
const registerSchema = Joi.object({
  email: Joi.string().email().required(),
  password: Joi.string().min(8).pattern(new RegExp('^(?=.*[a-z])(?=.*[A-Z])(?=.*[0-9])(?=.*[!@#\$%\^&\*])')).required()
    .messages({
      'string.pattern.base': 'Password must contain at least one lowercase letter, one uppercase letter, one number and one special character'
    }),
  firstName: Joi.string().min(2).max(50).required(),
  lastName: Joi.string().min(2).max(50).required()
});

const loginSchema = Joi.object({
  email: Joi.string().email().required(),
  password: Joi.string().required()
});

const refreshTokenSchema = Joi.object({
  refreshToken: Joi.string().required()
});

// Register endpoint
router.post('/register', asyncHandler(async (req, res) => {
  const tracker = new PerformanceTracker('user_registration');
  
  // Validate input
  const { error, value } = registerSchema.validate(req.body);
  if (error) {
    throw new ValidationError('Invalid input data', error.details);
  }

  const { email, password, firstName, lastName } = value;

  // Check if user already exists
  const existingUser = await db.queryBuilder()
    .select(['id'])
    .from('users')
    .where('email = ?', email)
    .first();

  if (existingUser) {
    throw new AppError('User with this email already exists', 409);
  }

  // Hash password
  const saltRounds = 12;
  const hashedPassword = await bcrypt.hash(password, saltRounds);

  // Create user in transaction
  const user = await db.withTransaction(async (client) => {
    const result = await client.query(
      'INSERT INTO users (email, password_hash, first_name, last_name, created_at) VALUES ($1, $2, $3, $4, NOW()) RETURNING id, email, first_name, last_name, created_at',
      [email, hashedPassword, firstName, lastName]
    );
    return result.rows[0];
  });

  // Generate tokens
  const { accessToken, refreshToken } = await generateTokens(user.id);

  // Store refresh token in Redis
  await redis.setWithExpiry(`refresh_token:${user.id}`, refreshToken, 7 * 24 * 60 * 60); // 7 days

  tracker.end({ userId: user.id });

  res.status(201).json({
    status: 'success',
    message: 'User registered successfully',
    data: {
      user: {
        id: user.id,
        email: user.email,
        firstName: user.first_name,
        lastName: user.last_name,
        createdAt: user.created_at
      },
      tokens: {
        accessToken,
        refreshToken
      }
    }
  });
}));

// Login endpoint
router.post('/login', asyncHandler(async (req, res) => {
  const tracker = new PerformanceTracker('user_login');
  
  // Validate input
  const { error, value } = loginSchema.validate(req.body);
  if (error) {
    throw new ValidationError('Invalid input data', error.details);
  }

  const { email, password } = value;

  // Check rate limiting
  const loginAttempts = await redis.get(`login_attempts:${email}`);
  if (loginAttempts && parseInt(loginAttempts) >= 5) {
    throw new AppError('Too many login attempts. Please try again later.', 429);
  }

  // Find user
  const user = await db.queryBuilder()
    .select(['id', 'email', 'password_hash', 'first_name', 'last_name', 'is_active'])
    .from('users')
    .where('email = ?', email)
    .first();

  if (!user || !user.is_active) {
    // Increment failed attempts
    await redis.increment(`login_attempts:${email}`, 300); // 5 minutes TTL
    throw new AuthenticationError('Invalid credentials');
  }

  // Verify password
  const isPasswordValid = await bcrypt.compare(password, user.password_hash);
  if (!isPasswordValid) {
    await redis.increment(`login_attempts:${email}`, 300);
    throw new AuthenticationError('Invalid credentials');
  }

  // Clear failed attempts
  await redis.delete(`login_attempts:${email}`);

  // Generate tokens
  const { accessToken, refreshToken } = await generateTokens(user.id);

  // Store refresh token
  await redis.setWithExpiry(`refresh_token:${user.id}`, refreshToken, 7 * 24 * 60 * 60);

  // Update last login
  await db.query('UPDATE users SET last_login = NOW() WHERE id = $1', [user.id]);

  tracker.end({ userId: user.id });

  res.json({
    status: 'success',
    message: 'Login successful',
    data: {
      user: {
        id: user.id,
        email: user.email,
        firstName: user.first_name,
        lastName: user.last_name
      },
      tokens: {
        accessToken,
        refreshToken
      }
    }
  });
}));

// Refresh token endpoint
router.post('/refresh', asyncHandler(async (req, res) => {
  const { error, value } = refreshTokenSchema.validate(req.body);
  if (error) {
    throw new ValidationError('Invalid input data', error.details);
  }

  const { refreshToken } = value;

  try {
    const decoded = jwt.verify(refreshToken, config.JWT_SECRET) as any;
    
    // Check if refresh token exists in Redis
    const storedToken = await redis.get(`refresh_token:${decoded.userId}`);
    if (!storedToken || storedToken !== refreshToken) {
      throw new AuthenticationError('Invalid refresh token');
    }

    // Generate new tokens
    const tokens = await generateTokens(decoded.userId);

    // Store new refresh token
    await redis.setWithExpiry(`refresh_token:${decoded.userId}`, tokens.refreshToken, 7 * 24 * 60 * 60);

    res.json({
      status: 'success',
      data: {
        tokens
      }
    });
  } catch (error) {
    throw new AuthenticationError('Invalid refresh token');
  }
}));

// Logout endpoint
router.post('/logout', asyncHandler(async (req, res) => {
  const authHeader = req.headers.authorization;
  if (!authHeader) {
    throw new AuthenticationError('No token provided');
  }

  const token = authHeader.split(' ')[1];
  
  try {
    const decoded = jwt.verify(token, config.JWT_SECRET) as any;
    
    // Remove refresh token from Redis
    await redis.delete(`refresh_token:${decoded.userId}`);

    res.json({
      status: 'success',
      message: 'Logout successful'
    });
  } catch (error) {
    throw new AuthenticationError('Invalid token');
  }
}));

// Helper function to generate tokens
async function generateTokens(userId: string) {
  const accessTokenPayload = {
    userId,
    type: 'access',
    iat: Math.floor(Date.now() / 1000)
  };

  const refreshTokenPayload = {
    userId,
    type: 'refresh',
    iat: Math.floor(Date.now() / 1000)
  };

  const accessToken = jwt.sign(accessTokenPayload, config.JWT_SECRET, {
    expiresIn: '15m'
  });

  const refreshToken = jwt.sign(refreshTokenPayload, config.JWT_SECRET, {
    expiresIn: config.JWT_EXPIRE
  });

  return { accessToken, refreshToken };
}

export { router as authRoutes };