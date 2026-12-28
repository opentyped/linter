import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runnerImport } from 'vite';

const {
  module: { ApiError },
} = await runnerImport('./src/api/error.ts');
const failure = { kind: 'invalid_argument', message: 'Too long' };

test('identical field messages keep the path without repeating the summary', () => {
  const fieldError = (field) =>
    new ApiError(
      {
        ...failure,
        details: { fields: [{ field, message: failure.message }] },
      },
      400,
    );
  assert.equal(String(fieldError('body')), 'Too long');
  assert.equal(String(fieldError('note')), 'note: Too long');
  assert.equal(String(new ApiError(failure, 400)), 'Too long');
});

test('a malformed field cannot expose the raw response', () => {
  const details = { fields: [{ field: 'secret', message: null }] };
  const error = new ApiError({ ...failure, details }, 400);
  assert.equal(String(error), 'Invalid server response (HTTP 400)');
});

test('only a unique HTTP status can recover a missing error kind', () => {
  assert.equal(new ApiError(null, 404).kind, 'not_found');
  assert.equal(new ApiError(null, 422).kind, 'failed_precondition');
  for (const status of [400, 409, 500, 599]) {
    assert.equal(new ApiError(null, status).kind, 'unknown');
  }
});

test('an explicit public kind resolves ambiguity and unknown kinds stay private', () => {
  const error = new ApiError({ kind: 'aborted', message: 'Refresh' }, 409);
  assert.equal(error.kind, 'aborted');
  const invalid = new ApiError({ kind: 'constructor', message: 'secret' }, 409);
  assert.equal(invalid.kind, 'unknown');
  assert.equal(String(invalid), 'Invalid server response (HTTP 409)');
});
