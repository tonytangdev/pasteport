package io.github.tonytangdev.phonepaste.screens

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.geometry.Size as Area

internal const val PLUG_LENGTH = 26f

/** How far from the corner a curve has to be pulled to look like part of a circle. */
private const val CIRCLE = 0.448f

private class Corner(val x: Float, val y: Float, val radius: Float)

/** The computer has a socket in the side that faces the device. */
internal fun computerShape(room: Room): Shape = BlockShape(room) { width, height ->
    val middle = width / 2
    listOf(
        Corner(0f, 0f, 30f),
        Corner(width, 0f, 30f),
        Corner(width, height, 30f),
        Corner(middle + 52, height, 8f),
        Corner(middle + 52, height - 30, 12f),
        Corner(middle - 52, height - 30, 12f),
        Corner(middle - 52, height, 8f),
        Corner(0f, height, 30f),
    )
}

/** The device has a plug, which sticks out of its own bounds. */
internal fun deviceShape(room: Room): Shape = BlockShape(room) { width, height ->
    val middle = width / 2
    listOf(
        Corner(0f, 0f, 30f),
        Corner(middle - 47, 0f, 8f),
        Corner(middle - 47, -PLUG_LENGTH, 12f),
        Corner(middle + 47, -PLUG_LENGTH, 12f),
        Corner(middle + 47, 0f, 8f),
        Corner(width, 0f, 30f),
        Corner(width, height, 30f),
        Corner(0f, height, 30f),
    )
}

/**
 * Described as if the blocks were stacked. Side by side is the same picture
 * mirrored along its diagonal, which turns top into left.
 */
private class BlockShape(private val room: Room, private val corners: (width: Float, height: Float) -> List<Corner>) :
    Shape {
    override fun createOutline(size: Area, layoutDirection: LayoutDirection, density: Density): Outline {
        val unit = density.density * room.scale
        val (width, height) = if (room.isWide) size.height to size.width else size.width to size.height
        val points = corners(width / unit, height / unit).map {
            val place = if (room.isWide) Offset(it.y, it.x) else Offset(it.x, it.y)
            place * unit to it.radius * unit
        }
        val path = Path()
        points.forEachIndexed { index, (corner, radius) ->
            val before = corner.towards(points[(index + points.size - 1) % points.size].first, radius)
            val after = corner.towards(points[(index + 1) % points.size].first, radius)
            if (index == 0) path.moveTo(before.x, before.y) else path.lineTo(before.x, before.y)
            val (bend, unbend) = corner.towards(before, radius * CIRCLE) to corner.towards(after, radius * CIRCLE)
            path.cubicTo(bend.x, bend.y, unbend.x, unbend.y, after.x, after.y)
        }
        path.close()
        return Outline.Generic(path)
    }

    private fun Offset.towards(other: Offset, distance: Float): Offset {
        val way = other - this
        return this + way * (distance / way.getDistance())
    }
}
