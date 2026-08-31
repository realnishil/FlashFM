use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum TaskAction {
    Copy { src: PathBuf, dest: PathBuf },
    Move { src: PathBuf, dest: PathBuf },
    Delete { target: PathBuf },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Queued,
    Running,
    Completed,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct TaskProgress {
    pub id: usize,
    pub action: TaskAction,
    pub status: TaskStatus,
    pub created_at: Instant,
}

pub struct TaskManager {
    pub progress: Arc<Mutex<Vec<TaskProgress>>>,
    sender: mpsc::Sender<(usize, TaskAction)>,
    next_id: usize,
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskManager {
    pub fn new() -> Self {
        let (tx, mut rx) = mpsc::channel(100);
        let progress = Arc::new(Mutex::new(Vec::<TaskProgress>::new()));

        let progress_clone = Arc::clone(&progress);

        // Spawn background worker
        tokio::spawn(async move {
            while let Some((id, action)) = rx.recv().await {
                // Update status to Running
                {
                    let mut p = progress_clone.lock().unwrap();
                    if let Some(task) = p.iter_mut().find(|t| t.id == id) {
                        task.status = TaskStatus::Running;
                    }
                }

                // Execute action
                let result = match &action {
                    TaskAction::Copy { src, dest } => tokio::fs::copy(src, dest).await.map(|_| ()),
                    TaskAction::Move { src, dest } => tokio::fs::rename(src, dest).await,
                    TaskAction::Delete { target } => {
                        if target.is_dir() {
                            tokio::fs::remove_dir_all(target).await
                        } else {
                            tokio::fs::remove_file(target).await
                        }
                    }
                };

                // Update status based on result
                {
                    let mut p = progress_clone.lock().unwrap();
                    if let Some(task) = p.iter_mut().find(|t| t.id == id) {
                        match result {
                            Ok(_) => task.status = TaskStatus::Completed,
                            Err(e) => task.status = TaskStatus::Failed(e.to_string()),
                        }
                    }
                }
            }
        });

        Self {
            progress,
            sender: tx,
            next_id: 0,
        }
    }

    pub async fn submit(&mut self, action: TaskAction) {
        let id = self.next_id;
        self.next_id += 1;

        {
            let mut p = self.progress.lock().unwrap();
            p.push(TaskProgress {
                id,
                action: action.clone(),
                status: TaskStatus::Queued,
                created_at: Instant::now(),
            });
        }

        let _ = self.sender.send((id, action)).await;
    }
}
