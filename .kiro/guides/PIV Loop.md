# PIV Loop

The following is a guideline for the development process -> Plan ➡️Implement ➡️Verify / Validate (PIV Loop)

## Planning

### Phase 1

During phase 1 of Planning, the user "vibe codes" and either generates a markdown summary OR the user will use the context / session as the summary of what it is the user is trying to create.  

This is where the user is trying to undersatand:

- Tech stack decisions

- Architectural patterns

- Constraints and conventions

- Creating stable resources

When the user has a clear idea of what the overall plan is, a Product Requirements Document (PRD) is created.  The @create-prd prompt can be used to generate this from the context or from a markdown:

```bash
@create-prd    # create the PRD from the context

# OR

@create-prd ./[vibe-plan-documnet.md]    # create the PRD from a markdown
User: "Use @PRD.md to execute @quickstart"
```

### Phase 2

This is where the PIV loop iteration begins.  The user now begins planning out the features of the application:

- Codebase analysis

- Documentation analysis

- Integration points

- Task specific rules

```bash
# Very SIMPLE example of how to proceed.  Feel free to add more details

User: "What feature do you recommend I work on?"

Agent: "I recommend you work on feature [XYZ]"

@create-plan [XYZ]
```

The user could also ask for the top 5 features to implement and recommend which one(s) to start with an why.  Use your judgement.

## Implementation

Once the feature planning document(s) are created, the next step in the process is to execute, or implement, the plan.  The user makes sure to review the plan before proceeding - it is IMPORTANT that the user understands the plan.  This is the user's opportunity to converse with the agent to clarify and make any changes.

Some things the user looks out for:

- Ensuring tools are being used correctly

- The correct files are being read and written to

- Tasks are being managed properly (is Archon being used?)

- "Thinking" tokens are being produced showing the coding agent understands the plan of attack.

```bash
User: "I reviewed the plan and noticed you did not 
include [ABC] as part of the tech stack - please update 
my system documents to include this (tech.md and feature plan)"
Agent: "You are absolutely right! I will update the tech.md file
and test plan to reflect the use of [ABC]"
```

Once the user is satisfied that the plan is robust, they can execute the implementation:

```bash
# Begin feature implementation

@execute [plan relative path].md    # copy the relative path of the file
```

## Validation

Once the feature has been implemented, it is the time to validate the code.  The user performs a code review to ensure that it is functioning as expected:

```bash
# Review the code
@code-review
```

The coding assistant will have run the applicable unit and integration tests.  The user may need to conduct manual verification tests as well.

This is also an opportunity to verify what went well and what didn't.  A system review takes place to identify areas where the "system" can be improved - the agent can identify what parts of the system need to be updated, and how.

```bash
# Create an execution report to identify issues
@execution-report
@system-review [file generated from execution report]
```

## Next Feature...

Now it is time for the user to move onto the next feature.  To know what that is:

```bash
# ask for the next feature
User: "What feature do you recommend on next.  Give me 5 tops features
and recommend which one you think I should do and why"
Agent: "Ok, here are the top 5 features you should work on..."
Agent: "I recommend you proceed with [XYZ] because..."
User: "Ok great, @create-plan [XYZ]"
```

The user keeps looping through the process until the MVP is completed.

![](C:\test\kiro-agent-team\PIV%20Loop.png)


