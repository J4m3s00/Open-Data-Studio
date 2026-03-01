import { createFileRoute } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import api from "@/lib/api";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  NoteResponseSchema,
  CreateNoteRequestSchema,
  UpdateNoteRequestSchema,
} from "@/generated/Notes";
import type { z } from "zod";

type CreateNoteRequest = z.infer<typeof CreateNoteRequestSchema>;
type UpdateNoteRequest = z.infer<typeof UpdateNoteRequestSchema>;

export const Route = createFileRoute("/_protected/notes/")({
  component: NotesPage,
});

function NotesPage() {
  const queryClient = useQueryClient();
  const [newNote, setNewNote] = useState<CreateNoteRequest>({
    title: "",
    content: "",
  });
  const [editingNote, setEditingNote] = useState<{
    id: string;
    data: UpdateNoteRequest;
  } | null>(null);

  // Fetch notes
  const { data: notes, isLoading } = useQuery({
    queryKey: ["notes"],
    queryFn: async () => {
      const res = await api.get("/notes");
      return NoteResponseSchema.array().parse(res.data);
    },
  });

  // Create note mutation
  const createMutation = useMutation({
    mutationFn: async (data: CreateNoteRequest) => {
      const res = await api.post("/notes", data);
      return NoteResponseSchema.parse(res.data);
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["notes"] });
      setNewNote({ title: "", content: "" });
    },
  });

  // Update note mutation
  const updateMutation = useMutation({
    mutationFn: async ({
      id,
      data,
    }: {
      id: string;
      data: UpdateNoteRequest;
    }) => {
      const res = await api.patch(`/notes/${id}`, data);
      return NoteResponseSchema.parse(res.data);
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["notes"] });
      setEditingNote(null);
    },
  });

  // Delete note mutation
  const deleteMutation = useMutation({
    mutationFn: async (id: string) => {
      await api.delete(`/notes/${id}`);
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["notes"] });
    },
  });

  const handleCreate = (e: React.FormEvent) => {
    e.preventDefault();
    if (newNote.title.trim() && newNote.content.trim()) {
      createMutation.mutate(newNote);
    }
  };

  const handleUpdate = (e: React.FormEvent) => {
    e.preventDefault();
    if (editingNote) {
      updateMutation.mutate(editingNote);
    }
  };

  if (isLoading) {
    return (
      <div className="container mx-auto px-4 py-8">
        <p>Loading notes...</p>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8 max-w-4xl">
      <h1 className="text-3xl font-bold mb-8">My Notes</h1>

      {/* Create Note Form */}
      <Card className="mb-8">
        <CardHeader>
          <CardTitle>Create New Note</CardTitle>
          <CardDescription>Add a new note to your collection</CardDescription>
        </CardHeader>
        <form onSubmit={handleCreate}>
          <CardContent className="space-y-4">
            <div>
              <Input
                placeholder="Note title"
                value={newNote.title}
                onChange={(e) =>
                  setNewNote({ ...newNote, title: e.target.value })
                }
                required
              />
            </div>
            <div>
              <Textarea
                placeholder="Note content"
                value={newNote.content}
                onChange={(e) =>
                  setNewNote({ ...newNote, content: e.target.value })
                }
                rows={4}
                required
              />
            </div>
          </CardContent>
          <CardFooter>
            <Button type="submit" disabled={createMutation.isPending}>
              {createMutation.isPending ? "Creating..." : "Create Note"}
            </Button>
          </CardFooter>
        </form>
      </Card>

      {/* Notes List */}
      <div className="space-y-4">
        {notes && notes.length === 0 && (
          <p className="text-muted-foreground text-center py-8">
            No notes yet. Create your first note above!
          </p>
        )}

        {notes?.map((note) => (
          <Card key={note.id}>
            {editingNote?.id === note.id ? (
              <form onSubmit={handleUpdate}>
                <CardHeader>
                  <Input
                    value={editingNote.data.title ?? note.title}
                    onChange={(e) =>
                      setEditingNote({
                        ...editingNote,
                        data: { ...editingNote.data, title: e.target.value },
                      })
                    }
                  />
                </CardHeader>
                <CardContent>
                  <Textarea
                    value={editingNote.data.content ?? note.content}
                    onChange={(e) =>
                      setEditingNote({
                        ...editingNote,
                        data: { ...editingNote.data, content: e.target.value },
                      })
                    }
                    rows={4}
                  />
                </CardContent>
                <CardFooter className="gap-2">
                  <Button type="submit" disabled={updateMutation.isPending}>
                    {updateMutation.isPending ? "Saving..." : "Save"}
                  </Button>
                  <Button
                    type="button"
                    variant="outline"
                    onClick={() => setEditingNote(null)}
                  >
                    Cancel
                  </Button>
                </CardFooter>
              </form>
            ) : (
              <>
                <CardHeader>
                  <CardTitle>{note.title}</CardTitle>
                  <CardDescription>
                    {new Date(note.createdAt).toLocaleDateString()} at{" "}
                    {new Date(note.createdAt).toLocaleTimeString()}
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <p className="whitespace-pre-wrap">{note.content}</p>
                </CardContent>
                <CardFooter className="gap-2">
                  <Button
                    variant="outline"
                    onClick={() =>
                      setEditingNote({
                        id: note.id,
                        data: { title: note.title, content: note.content },
                      })
                    }
                  >
                    Edit
                  </Button>
                  <Button
                    variant="destructive"
                    onClick={() => {
                      if (
                        confirm("Are you sure you want to delete this note?")
                      ) {
                        deleteMutation.mutate(note.id);
                      }
                    }}
                    disabled={deleteMutation.isPending}
                  >
                    {deleteMutation.isPending ? "Deleting..." : "Delete"}
                  </Button>
                </CardFooter>
              </>
            )}
          </Card>
        ))}
      </div>
    </div>
  );
}
