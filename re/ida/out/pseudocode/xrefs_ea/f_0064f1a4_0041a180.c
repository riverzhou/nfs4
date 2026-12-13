int __usercall sub_41A180@<eax>(int result@<eax>, int a2@<edx>)
{
  int v2; // [esp+0h] [ebp-Ch]
  int v3; // [esp+8h] [ebp-4h]

  v2 = result;
  v3 = *(_DWORD *)(result + 1476);
  if ( (*(_BYTE *)(result + 504) & 1) != 0
    && dword_7C4CF0 == 0
    && dword_7C4CE4 == 16
    && *(int *)(result + 248) > 294
    && *(int *)(result + 248) < 361 )
  {
    dword_5CCE8C -= 40;
  }
  else if ( 7 - *(_DWORD *)(dword_64F1A4 + 84 * a2 + 68) > v3
         || (result = *(_DWORD *)(dword_64F1A4 + 84 * a2 + 72) + 6) < v3 )
  {
    result = dword_64F1A4 + 84 * *(_DWORD *)(v2 + 248);
    if ( 7 - *(_DWORD *)(result + 68) <= v3 )
    {
      result = *(_DWORD *)(result + 72) + 6;
      if ( result >= v3 )
      {
        if ( v3 >= 7 )
          dword_5CCE8C += 40;
        else
          dword_5CCE94 += 40;
      }
    }
  }
  return result;
}
