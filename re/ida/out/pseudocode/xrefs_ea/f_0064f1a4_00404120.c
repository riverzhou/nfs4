BOOL __usercall sub_404120@<eax>(int a1@<eax>)
{
  int v1; // ecx
  BOOL result; // eax
  int v3; // [esp+4h] [ebp-10h]
  int v4; // [esp+8h] [ebp-Ch]
  int v5; // [esp+Ch] [ebp-8h]

  v5 = *(_DWORD *)(*(_DWORD *)(a1 + 1908) + 12);
  result = false;
  if ( v5 != 0
    && *(_DWORD *)(v5 + 16) != 0
    && *(_DWORD *)(84 * *(_DWORD *)(a1 + 248) + dword_64F1A4 + 72)
     + *(_DWORD *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 248) + 68) <= 3 )
  {
    v3 = sub_41CA10(30.0, 0, 400);
    v4 = sub_41C9C0(v1, v3);
    if ( v4 > 0 && v4 < 104 )
      return true;
  }
  return result;
}
