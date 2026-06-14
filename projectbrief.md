# Project Brief

**Thesis title**: Design and Implementation of a Classroom Management System with LLM-Based Test Quality Evaluation and Online Assessment

## Overview
A Classroom Management Web Application that helps teachers and students organize classes digitally.

## Core Goals
- Provide a simple platform for teachers to create and manage classes
- Allow students to discover and join classes
- Handle user authentication (register, login, logout)

## Target Audience
- Teachers who want to organize their classroom digitally
- Students who need a central place for class materials and communication

## Scope (v1)
- User registration and login
- Create a class (creator becomes teacher)
- Join a class via code (joiner becomes student)
- Delete a class (creator only)
- AI-powered test quality analysis: upload test file → AI parses questions, checks difficulty, suggests replacements
- Online test taking: teacher publishes test → students take it → auto-graded
- Question + answer shuffling (unique per student) — prevents answer-copying
- No backtracking — students cannot go back to previous questions
- Anti-cheat: tab switch detection (warning → auto-submit)

## Thesis Focus
System architecture and integration patterns: how a Rust/Axum backend, React frontend, PocketBase database, and OpenAI API are composed into a working classroom management system. AI is used as an external service (not novel model training).

## Future Possibilities
- Real-time announcements
- File sharing
- More granular permissions
- Face cam proctoring
