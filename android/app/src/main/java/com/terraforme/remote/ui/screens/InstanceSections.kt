package com.terraforme.remote.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.terraforme.remote.data.ChatMessage
import com.terraforme.remote.data.TeamBot
import com.terraforme.remote.ui.theme.DarkBackground
import com.terraforme.remote.ui.theme.DarkSurface
import com.terraforme.remote.ui.theme.ErrorRed
import com.terraforme.remote.ui.theme.RunningBlue
import com.terraforme.remote.ui.theme.SuccessGreen
import com.terraforme.remote.ui.theme.TextMuted
import com.terraforme.remote.ui.theme.TextPrimary
import com.terraforme.remote.ui.theme.TextSecondary

/** O nome da instância com o menu das telas dela. */
@Composable
fun InstanceMenu(title: String, onSection: (String) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        Row(Modifier.clickable { open = true }, verticalAlignment = Alignment.CenterVertically) {
            Text(title, color = TextPrimary, fontWeight = FontWeight.Bold)
            Icon(Icons.Default.ArrowDropDown, contentDescription = "Menu", tint = TextPrimary)
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            listOf("Chat", "Terminal", "Teams", "Docs", "Configurações").forEach { section ->
                DropdownMenuItem(text = { Text(section) }, onClick = { open = false; onSection(section) })
            }
        }
    }
}

/** A moldura das telas da instância: o menu no título e o voltar. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SectionFrame(
    title: String,
    onSection: (String) -> Unit,
    onBack: () -> Unit,
    content: @Composable () -> Unit
) {
    Scaffold(
        topBar = {
            TopAppBar(
                title = { InstanceMenu(title, onSection) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Voltar", tint = TextPrimary)
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = DarkSurface)
            )
        },
        containerColor = DarkBackground
    ) { padding ->
        Box(Modifier.fillMaxSize().padding(padding).padding(16.dp)) { content() }
    }
}

/**
 * Os bots do Teams com a função e a tarefa; sob cada um, os subagentes e as
 * execuções. O toque no bot mostra o histórico dele; na execução, o detalhe.
 */
@Composable
fun TeamsScreen(
    title: String,
    bots: List<TeamBot>,
    history: List<ChatMessage>,
    onOpenBot: (String) -> Unit,
    onOpenRun: (String) -> Unit,
    onSection: (String) -> Unit,
    onBack: () -> Unit
) {
    var bot by remember { mutableStateOf<TeamBot?>(null) }
    val shown = bot
    BackHandler(enabled = shown != null) { bot = null }
    SectionFrame(title, onSection, onBack = { if (shown != null) bot = null else onBack() }) {
        if (shown != null) {
            Column {
                Text(shown.name, color = TextPrimary, fontWeight = FontWeight.Bold)
                ChatView(history, Modifier.weight(1f).fillMaxWidth())
            }
            return@SectionFrame
        }
        if (bots.isEmpty()) {
            Text("A aba Teams não está aberta neste terra.", color = TextSecondary)
            return@SectionFrame
        }
        LazyColumn {
            items(bots) { b ->
                Column(
                    Modifier.fillMaxWidth().clickable { bot = b; onOpenBot(b.id) }.padding(vertical = 8.dp)
                ) {
                    Text(
                        (if (b.running) "● " else "○ ") + b.name,
                        color = if (b.running) RunningBlue else TextPrimary,
                        fontWeight = FontWeight.Bold
                    )
                    Text(b.role, color = TextMuted, fontSize = 12.sp)
                    b.task?.let { Text(it, color = TextSecondary, fontSize = 12.sp) }
                }
                b.subagents.forEach { s ->
                    Text("  └ ${s.note} · ${s.status}", color = TextMuted, fontSize = 12.sp)
                }
                b.runs.forEach { r ->
                    Text(
                        "  └ ▶ ${r.agent} · ${r.state}",
                        color = when (r.color) {
                            "success" -> SuccessGreen
                            "danger" -> ErrorRed
                            else -> TextMuted
                        },
                        fontSize = 12.sp,
                        modifier = Modifier.fillMaxWidth().clickable { onOpenRun(r.id) }.padding(vertical = 4.dp)
                    )
                }
            }
        }
    }
}

/**
 * Uma lista (terminais ou arquivos do docs/) e, ao tocar, o texto do
 * escolhido: a saída do terminal em fonte fixa ou o arquivo em Markdown.
 */
@Composable
fun FilesScreen(
    title: String,
    empty: String,
    names: List<String>,
    open: String?,
    text: String?,
    markdown: Boolean,
    onOpen: (String) -> Unit,
    onClose: () -> Unit,
    onSection: (String) -> Unit,
    onBack: () -> Unit
) {
    SectionFrame(title, onSection, onBack = { if (open != null) onClose() else onBack() }) {
        if (open == null) {
            if (names.isEmpty()) Text(empty, color = TextSecondary)
            LazyColumn {
                items(names) { name ->
                    Text(
                        name,
                        color = TextPrimary,
                        fontFamily = FontFamily.Monospace,
                        modifier = Modifier.fillMaxWidth().clickable { onOpen(name) }.padding(vertical = 10.dp)
                    )
                }
            }
            return@SectionFrame
        }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            Text(open, color = TextMuted, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
            when {
                text == null -> Text("Carregando...", color = TextMuted)
                markdown -> Markdown(text)
                else -> SelectionContainer {
                    Text(
                        text,
                        color = TextPrimary,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 12.sp,
                        modifier = Modifier.horizontalScroll(rememberScrollState())
                    )
                }
            }
        }
    }
}
