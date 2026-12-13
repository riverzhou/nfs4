int __usercall sub_54D7C0@<eax>(_DWORD *a1@<edx>, int *a2@<ecx>, char *a3@<ebx>)
{
  char *v4; // ebp
  int *v5; // esi
  int result; // eax
  int v7; // [esp+0h] [ebp-18h] BYREF
  char v8; // [esp+4h] [ebp-14h] BYREF
  int v9; // [esp+8h] [ebp-10h]

  v4 = a3;
  v5 = a2;
  if ( a3 == nullptr )
    v4 = &v8;
  if ( a2 == nullptr )
    v5 = &v7;
  if ( sub_566F90(a1, 562) == 0 )
  {
    *a1 = 0;
    v9 = 0;
    *v5 = 0;
LABEL_7:
    result = v9;
    *(_DWORD *)v4 = 0;
    return result;
  }
  v9 = 1;
  if ( sub_567300(0) != 0 )
    goto LABEL_7;
  sub_567900();
  *a1 = 0;
  v9 = 0;
  *v5 = 0;
  result = v9;
  *(_DWORD *)v4 = 0;
  return result;
}
